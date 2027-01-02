//! The other side's voice, out of packets that come late, twice, or never.
//!
//! The jitter buffer holds as little as the line allows, stretches or shortens
//! words where nobody hears it, and asks the decoder for what is missing. A
//! packet carries a rough copy of up to a second of what went before it, so
//! most of what the line loses comes back with the next one that arrives.

use std::sync::{
    Arc,
    atomic::{AtomicU8, Ordering::Relaxed},
};

use neteq::{
    AudioFrame, Config, NetEq, RtpHeader, RtpPacketInfo, SdpAudioFormat,
    api::audio_decoder::{
        AudioDecoder, AudioDecoderFactory, DecodeResult, EncodedAudioFrame, ParseResult, SpeechType,
    },
};
use opurs::{
    Channels, Complexity, Decoder, Input, SampleRate,
    dred::{Dred, DredDecoder, Processing},
    packet::{self, Packet as Opus},
};

use super::{FRAME, RATE, STEP};

/// The only kind of packet there is.
const KIND: u8 = 96;
/// Frames of a gap that are looked for in the packet behind it.
const MOST: u32 = 52;
/// How many packets are searched for copies at most before the next 10 ms are
/// given out. It is the one thing a packet asks for that costs much more than
/// the packet itself.
const LOOKS: u8 = 2;
/// How long a packet waits at least, in ms. Two clocks that run apart move the
/// packets past the moment they are wanted, every few minutes, and on a line
/// without any delay of its own there was nothing between that and a gap.
const LEAST: i32 = 40;
/// The share of a past gap that still counts a second later.
const KEEP: f32 = 0.93;
/// So many gaps are more than one that happens.
const AGAIN: f32 = 1.6;
/// Samples of the longest packet there can be.
const LONGEST: usize = 5760;

/// What came over the line.
#[derive(Clone, Copy, Debug)]
pub struct Packet<'a> {
    /// Counts the packets.
    pub number: u16,
    /// Counts the samples before it.
    pub at: u32,
    /// What the other side's [`super::Speaker`] gave, or whatever they sent
    /// instead.
    pub bytes: &'a [u8],
}

/// How it has gone so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Account {
    /// Samples given out.
    pub given: u64,
    /// Of those, samples nobody said.
    pub invented: u64,
    /// How often that began.
    pub gaps: u64,
    /// Samples left out to catch up.
    pub hurried: u64,
    /// Samples put in to wait.
    pub slowed: u64,
    /// Milliseconds that wait in the buffer.
    pub waiting: u32,
    /// Milliseconds that should.
    pub wanted: u32,
}

/// Puts a voice back together.
pub struct Ear {
    net: NetEq,
    frame: AudioFrame,
    /// How many packets may still be searched for copies.
    looks: Arc<AtomicU8>,
    /// Gaps up to the last second that was asked about, and lately.
    gaps: u64,
    lately: f32,
}

impl Default for Ear {
    fn default() -> Self {
        Self::new()
    }
}

impl Ear {
    /// For one call, from its first packet.
    pub fn new() -> Self {
        let config = Config {
            enable_fast_accelerate: true,
            min_delay_ms: LEAST,
            ..Config::default()
        };
        let looks = Arc::new(AtomicU8::new(LOOKS));
        let mut net = NetEq::builder(config)
            .decoder_factory(Arc::new(Words(Arc::clone(&looks))))
            .build();
        net.register_payload_type(KIND.into(), &SdpAudioFormat::new("opus", RATE as i32, 2));
        Self {
            net,
            frame: AudioFrame::new(),
            looks,
            gaps: 0,
            lately: 0.,
        }
    }

    /// Takes what arrived. What is no packet is left out.
    pub fn take(&mut self, packet: Packet<'_>) {
        let header = RtpHeader {
            marker_bit: false,
            payload_type: KIND,
            sequence_number: packet.number,
            timestamp: packet.at,
            ssrc: 1,
        };
        let info = RtpPacketInfo::new(&header, None);
        // It is refused when it is damaged, and then it is as good as lost.
        let _ = self.net.insert_packet(&header, packet.bytes, info);
    }

    /// The next 10 ms for the loudspeaker.
    pub fn give(&mut self, out: &mut [f32; STEP]) {
        out.fill(0.);
        self.looks.store(LOOKS, Relaxed);
        if self.net.get_audio(&mut self.frame, None).is_err() || self.frame.muted() {
            return;
        }
        for (out, sample) in out.iter_mut().zip(self.frame.data()) {
            *out = f32::from(*sample) / 32_768.;
        }
    }

    /// Whether the words break off again and again, two gaps within some ten
    /// seconds and more. To be asked once a second.
    pub fn breaks(&mut self) -> bool {
        let gaps = self.account().gaps;
        let new = u8::try_from(gaps.saturating_sub(self.gaps)).unwrap_or(u8::MAX);
        self.gaps = gaps;
        self.lately = self.lately * KEEP + f32::from(new.min(10));
        self.lately >= AGAIN
    }

    /// How it has gone so far.
    pub fn account(&self) -> Account {
        let life = self.net.lifetime_statistics();
        Account {
            given: life.total_samples_received,
            invented: life.concealed_samples,
            gaps: life.concealment_events,
            hurried: life.removed_samples_for_acceleration,
            slowed: life.inserted_samples_for_deceleration,
            waiting: u32::try_from(self.net.filtered_current_delay_ms()).unwrap_or(0),
            wanted: u32::try_from(self.net.target_delay_ms()).unwrap_or(0),
        }
    }
}

struct Words(Arc<AtomicU8>);

impl AudioDecoderFactory for Words {
    fn make_decoder(&self, _: &SdpAudioFormat) -> Option<Box<dyn AudioDecoder>> {
        let mut decoder = Decoder::new(SampleRate::Hz48000, Channels::Mono).ok()?;
        decoder.set_complexity(Complexity::try_from(5).ok()?);
        Some(Box::new(Mouth {
            decoder,
            copies: DredDecoder::new().ok()?,
            copy: Box::new(Dred::new()),
            of: None,
            newest: None,
            looks: Arc::clone(&self.0),
        }))
    }
}

/// Says what packets hold, and what those that are missing held.
struct Mouth {
    decoder: Decoder,
    copies: DredDecoder,
    /// The copies in the packet `of`.
    copy: Box<Dred>,
    of: Option<u32>,
    /// Where the newest packet ends.
    newest: Option<u32>,
    looks: Arc<AtomicU8>,
}

/// Which part of a packet is meant.
#[derive(Clone, Copy)]
enum Part {
    /// What it is there for.
    Whole,
    /// The frame before it, in the codec's own way.
    Before,
    /// What lies this many samples before it.
    Copy(u32),
}

struct Piece {
    at: u32,
    part: Part,
    length: usize,
    bytes: Arc<[u8]>,
}

impl EncodedAudioFrame for Piece {
    fn duration(&self) -> usize {
        self.length
    }

    fn is_dtx_packet(&self) -> bool {
        matches!(self.part, Part::Whole) && self.bytes.len() <= 2
    }

    fn decode(&self, decoder: &mut dyn AudioDecoder, out: &mut [i16]) -> Option<DecodeResult> {
        // The buffer knows decoders only by what every one of them can do, so
        // what this one has to know stands before the packet.
        let (kind, back) = match self.part {
            Part::Whole => (0, 0),
            Part::Before => (1, 0),
            Part::Copy(back) => (2, back),
        };
        let mut told = Vec::with_capacity(HEAD + self.bytes.len());
        told.push(kind);
        told.extend(back.to_le_bytes());
        told.extend(self.at.to_le_bytes());
        told.extend(&*self.bytes);
        let out = out.get_mut(..self.length)?;
        let mut speech = SpeechType::Speech;
        let count = decoder.decode(&told, RATE as i32, out, &mut speech);
        Some(DecodeResult {
            num_decoded_samples: usize::try_from(count).ok()?,
            speech_type: speech,
        })
    }
}

const HEAD: usize = 9;

impl Mouth {
    fn say(&mut self, told: &[u8], out: &mut [i16]) -> Option<usize> {
        let (head, bytes) = told.split_first_chunk::<HEAD>()?;
        let [kind, rest @ ..] = head;
        let (back, at) = rest.split_first_chunk::<4>()?;
        let back = u32::from_le_bytes(*back);
        let at = u32::from_le_bytes(at.try_into().ok()?);
        match kind {
            0 => self.decoder.decode(Input::Packet(bytes), out).ok(),
            1 => self.decoder.decode(Input::Fec(bytes), out).ok(),
            _ => {
                if self.of != Some(at) {
                    self.of = None;
                    let rate = SampleRate::Hz48000;
                    self.copies
                        .parse(bytes, RATE as usize, rate, Processing::Now, &mut self.copy)
                        .ok()?;
                    self.of = Some(at);
                }
                self.decoder
                    .decode_dred(&self.copy, back as usize, out)
                    .ok()
            }
        }
    }

    /// How many samples before this packet its copies reach.
    fn reach(&mut self, bytes: &[u8], at: u32, most: u32) -> u32 {
        let Some(left) = self.looks.load(Relaxed).checked_sub(1) else {
            return 0;
        };
        self.looks.store(left, Relaxed);
        self.of = None;
        let rate = SampleRate::Hz48000;
        let most = most as usize;
        let span = self
            .copies
            .parse(bytes, most, rate, Processing::Deferred, &mut self.copy);
        let Ok(span) = span else { return 0 };
        if span.available == 0 || self.copies.process(&mut self.copy).is_err() {
            return 0;
        }
        self.of = Some(at);
        u32::try_from(span.available).unwrap_or(0)
    }
}

impl AudioDecoder for Mouth {
    fn parse_payload(&mut self, bytes: Vec<u8>, at: u32) -> Vec<ParseResult> {
        let Ok(length) = packet::count_samples(&bytes, SampleRate::Hz48000) else {
            return Vec::new();
        };
        if length == 0 || length > LONGEST {
            return Vec::new();
        }
        let bytes: Arc<[u8]> = bytes.into();
        let piece = |part, length| {
            Box::new(Piece {
                at,
                part,
                length,
                bytes: Arc::clone(&bytes),
            })
        };
        let mut found = Vec::new();
        let end = at.wrapping_add(length as u32);
        // Newer than all before: how much is missing in between?
        let gap = self.newest.map_or(0, |newest| at.wrapping_sub(newest));
        if self.newest.is_none() || gap < 1 << 31 {
            self.newest = Some(end);
            let frames = (gap / FRAME as u32).min(MOST);
            if frames > 0 {
                if Opus::parse(&bytes).is_ok_and(|packet| packet.has_lbrr()) {
                    let at = at.wrapping_sub(FRAME as u32);
                    found.push(ParseResult::new(at, 1, piece(Part::Before, FRAME)));
                }
                let reach = self.reach(&bytes, at, frames * FRAME as u32) / FRAME as u32;
                for back in (1..=frames.min(reach)).rev() {
                    let back = back * FRAME as u32;
                    let part = Part::Copy(back);
                    found.push(ParseResult::new(
                        at.wrapping_sub(back),
                        2,
                        piece(part, FRAME),
                    ));
                }
            }
        }
        found.push(ParseResult::new(at, 0, piece(Part::Whole, length)));
        found
    }

    fn decode_internal(
        &mut self,
        told: &[u8],
        _: i32,
        out: &mut [i16],
        speech: &mut SpeechType,
    ) -> i32 {
        *speech = SpeechType::Speech;
        self.say(told, out)
            .and_then(|count| i32::try_from(count).ok())
            .unwrap_or(-1)
    }

    fn generate_plc(&mut self, wanted: usize, out: &mut Vec<i16>) {
        // The buffer wants a number below nothing when it still has more than
        // enough, and then stops at being given less. Given none at all it
        // helps itself.
        if wanted > LONGEST {
            return;
        }
        while out.len() < wanted {
            let at = out.len();
            out.resize(at + STEP, 0);
            if self.decoder.decode(Input::Lost, &mut out[at..]).is_err() {
                out.clear();
                return;
            }
        }
    }

    fn reset(&mut self) {
        self.decoder.reset();
        self.newest = None;
    }

    fn sample_rate_hz(&self) -> i32 {
        RATE as i32
    }

    fn channels(&self) -> usize {
        1
    }
}
