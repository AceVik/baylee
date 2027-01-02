//! The line between the two ends of a call: a way through both networks,
//! encryption from end to end, and packets of sound and pictures.
//!
//! Nothing here opens a socket or reads a clock. Whoever runs the call hands
//! in what arrived and the time, and after each of those calls takes
//! [`Wire::poll`] until it says how long to wait.
//!
//! The two ends find each other with letters that travel sealed between the
//! two accounts ([`Wire::call`], [`Wire::answer`], [`Wire::settle`]). A letter
//! names the certificate the encryption must show, so nobody between the two
//! ends can stand in for one of them.

use std::{
    collections::VecDeque,
    net::{IpAddr, SocketAddr},
    time::{Duration, Instant},
};

use str0m::{
    Candidate, Event, IceConnectionState, Input, Output, Rtc, RtcError,
    bwe::{Bitrate, BweKind},
    change::{SdpAnswer, SdpOffer, SdpPendingOffer},
    format::Codec,
    media::{Direction, Frequency, KeyframeRequestKind, MediaKind, MediaTime, Mid, Pt},
    net::{Protocol, Receive},
    rtp::Extension,
};

use crate::voice::RATE;

mod note;

pub use note::Note;

/// So many pictures wait for one that is missing as a whole, which happens to
/// small ones. With the library's 30 the last of a hundred takes half a second
/// on a line that loses a tenth, and with this 0.3 s, for one picture more in a
/// hundred that does not come. With six the line gets no time to send it again.
const HELD_BACK: usize = 8;

/// The most bytes a letter may have.
pub const MOST_LETTER: usize = 3 * 1024;
/// The most bytes the line of one address may have.
const MOST_PLACE: usize = 256;
/// The most addresses taken from the other side.
const MOST_PLACES: usize = 24;
/// The most bytes of the names the two ends know each other by while they look
/// for a way. Ours have 16 and 22; the library stops at longer ones than it
/// has room for.
const MOST_NAME: usize = 64;
/// The most streams the other side may name; a call has three.
const MOST_STREAMS: usize = 8;
/// From how many places the other side may look for a way at once.
const MOST_KNOCKED: usize = 32;
/// The most packets that are kept until their way is known to work.
const MOST_EARLY: usize = 4;
/// How many packets back the copies of a voice lie when copies are on.
const COPIES: [u32; 3] = [1, 2, 3];
/// Bits a second the line is taken to carry before anything is measured.
pub(crate) const FIRST_ROOM: u64 = 600_000;

/// Why the line does not work.
#[derive(Debug)]
pub enum Error {
    /// What the other side wrote is no letter of a call.
    Letter,
    /// The library gave up.
    Line(RtcError),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Letter => f.write_str("not a letter of a call"),
            Self::Line(error) => write!(f, "the line gave up: {error}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<RtcError> for Error {
    fn from(error: RtcError) -> Self {
        Self::Line(error)
    }
}

/// How pictures are coded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coding {
    /// The smallest files.
    Av1,
    /// Nearly as small.
    H265,
    /// What everything can.
    H264,
}

impl Coding {
    fn of(codec: Codec) -> Option<Self> {
        Some(match codec {
            Codec::Av1 => Self::Av1,
            Codec::H265 => Self::H265,
            Codec::H264 => Self::H264,
            _ => return None,
        })
    }
}

/// Where an address comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The machine's own.
    Own,
    /// The one the network shows to the outside, for the own one given.
    Outside(SocketAddr),
    /// The server's, for the own one given.
    Server(SocketAddr),
}

/// A piece of the other side's voice.
#[derive(Debug)]
pub struct Sound {
    /// Counts up by one for every packet, and starts anew after the last.
    pub number: u16,
    /// In samples.
    pub at: u32,
    /// As Opus made them.
    pub bytes: std::sync::Arc<[u8]>,
}

/// One picture of the other side.
#[derive(Debug)]
pub struct Film {
    /// How it is coded.
    pub coding: Coding,
    /// In 1/90 000 s.
    pub at: u64,
    /// Can be shown without the ones before it.
    pub fresh: bool,
    /// None was lost between the last one and this.
    pub follows: bool,
    /// The whole coded picture.
    pub bytes: std::sync::Arc<[u8]>,
}

/// How the line does, once a second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Health {
    /// There and back.
    pub trip: Option<Duration>,
    /// The share of the packets that goes missing, on the worse of both ways.
    pub loss: Option<f32>,
}

/// What the line wants or brings.
#[derive(Debug)]
pub enum Happens {
    /// Send these bytes.
    Send {
        /// The own address they leave from.
        from: SocketAddr,
        /// Where they go.
        to: SocketAddr,
        /// One datagram.
        bytes: Vec<u8>,
    },
    /// Nothing more until then; call [`Wire::tick`] at that time.
    Wait(Instant),
    /// The two ends hear each other.
    Up,
    /// Nothing has come for a while. It may come back.
    Down,
    /// It is over.
    Over,
    /// A piece of the other side's voice.
    Sound(Sound),
    /// A picture of the other side.
    Film(Film),
    /// The other side needs a picture that stands for itself.
    Fresh,
    /// Bits a second the line carries.
    Room(u64),
    /// How the line does.
    Health(Health),
    /// What the other side says of itself.
    Note(Note),
}

/// One end of the line.
pub struct Wire {
    rtc: Rtc,
    pending: Option<SdpPendingOffer>,
    sound: Option<Mid>,
    film: Option<Mid>,
    places: usize,
    /// Where requests came from since the two ends last looked for each other.
    knocked: Vec<SocketAddr>,
    /// Packets from one of those places that came before the way to it was
    /// known to work, and the time.
    early: VecDeque<(SocketAddr, SocketAddr, Vec<u8>)>,
    now: Instant,
    /// The streams the other side named in its first letter.
    streams: Vec<String>,
    /// The own addresses given since [`Wire::again`]. The library forgets
    /// them when the answer comes.
    anew: Option<Vec<Candidate>>,
    note: Note,
    /// Packets of the voice until the note goes along again.
    until_note: u8,
    /// How often it still goes along with every packet.
    often: u8,
    theirs: Option<Note>,
}

impl Wire {
    fn new(now: Instant, rtc: Rtc) -> Self {
        Self {
            rtc,
            pending: None,
            sound: None,
            film: None,
            places: 0,
            knocked: Vec::new(),
            early: VecDeque::new(),
            now,
            streams: Vec::new(),
            anew: None,
            note: Note::default(),
            until_note: 0,
            often: 0,
            theirs: None,
        }
    }

    fn rtc(now: Instant, codings: &[Coding]) -> Rtc {
        let has = |coding| codings.contains(&coding);
        let mut config = Rtc::builder()
            .clear_codecs()
            .enable_opus(true, true)
            .set_red_distances(&COPIES)
            .enable_av1(has(Coding::Av1))
            .enable_h265(has(Coding::H265))
            .clear_extension_map()
            .set_extension(1, note::extension())
            .set_extension(3, Extension::TransportSequenceNumber)
            .set_extension(4, Extension::RtpMid)
            .set_extension(13, Extension::VideoOrientation)
            .enable_bwe(Some(Bitrate::from(FIRST_ROOM)))
            .set_stats_interval(Some(Duration::from_secs(1)))
            // The ear puts the voice in order itself, and knows what to do
            // about gaps.
            .set_reordering_size_audio(0)
            .set_reordering_size_video(HELD_BACK);
        if has(Coding::H264) {
            // The library's own list has seven of them and fills a letter.
            let codecs = config.codec_config();
            for (number, again, profile) in [(108, 109, 0x42_e01f), (114, 115, 0x64_001f)] {
                codecs.add_h264(number.into(), Some(again.into()), true, profile);
            }
        }
        config.build(now)
    }

    /// Begins a call: this end, and the letter for the other one.
    ///
    /// # Errors
    /// The library gives up.
    pub fn call(now: Instant, codings: &[Coding]) -> Result<(Self, String), Error> {
        let mut rtc = Self::rtc(now, codings);
        let mut change = rtc.sdp_api();
        let sound = change.add_media(MediaKind::Audio, Direction::SendRecv, None, None, None);
        let film = (!codings.is_empty())
            .then(|| change.add_media(MediaKind::Video, Direction::SendRecv, None, None, None));
        let (offer, pending) = change.apply().ok_or(Error::Letter)?;
        let wire = Self {
            pending: Some(pending),
            sound: Some(sound),
            film,
            ..Self::new(now, rtc)
        };
        Ok((wire, offer.to_sdp_string()))
    }

    /// Takes a call: this end, and the letter back.
    ///
    /// # Errors
    /// `letter` is none, or the library gives up.
    pub fn answer(now: Instant, codings: &[Coding], letter: &str) -> Result<(Self, String), Error> {
        let mut wire = Self::new(now, Self::rtc(now, codings));
        let (offer, places) = wire.read(letter)?;
        let offer = SdpOffer::from_sdp_string(&offer).map_err(|_| Error::Letter)?;
        let answer = wire.rtc.sdp_api().accept_offer(offer)?;
        wire.look_at(&places);
        Ok((wire, answer.to_sdp_string()))
    }

    /// Looks for another way between the two ends, because the one they had
    /// broke or this end moved to another network. The letter for the other
    /// side, whose answer goes to [`Wire::settle`]. All own addresses are to
    /// be given anew.
    ///
    /// # Errors
    /// The library gives up.
    pub fn again(&mut self) -> Result<String, Error> {
        let mut change = self.rtc.sdp_api();
        change.ice_restart(false);
        let (offer, pending) = change.apply().ok_or(Error::Letter)?;
        self.pending = Some(pending);
        self.places = 0;
        self.anew = Some(Vec::new());
        Ok(offer.to_sdp_string())
    }

    /// Answers the letter of [`Wire::again`].
    ///
    /// # Errors
    /// `letter` is none, or the library gives up.
    pub fn again_too(&mut self, letter: &str) -> Result<String, Error> {
        let (offer, places) = self.read(letter)?;
        let offer = SdpOffer::from_sdp_string(&offer).map_err(|_| Error::Letter)?;
        // The other side's offer stands, whatever this end had asked.
        self.pending = None;
        self.anew = None;
        let answer = self.rtc.sdp_api().accept_offer(offer)?;
        self.places = 0;
        self.look_at(&places);
        Ok(answer.to_sdp_string())
    }

    /// Takes the letter back from the other side.
    ///
    /// # Errors
    /// `letter` is none, or answers nothing that was asked.
    pub fn settle(&mut self, letter: &str) -> Result<(), Error> {
        let (answer, places) = self.read(letter)?;
        let answer = SdpAnswer::from_sdp_string(&answer).map_err(|_| Error::Letter)?;
        let pending = self.pending.take().ok_or(Error::Letter)?;
        self.rtc.sdp_api().accept_answer(pending, answer)?;
        for found in self.anew.take().into_iter().flatten() {
            self.rtc.add_local_candidate(found);
        }
        self.look_at(&places);
        Ok(())
    }

    /// Takes a letter apart before the library sees it: the library would use
    /// every address in it, and keep every stream that it names.
    fn read(&mut self, letter: &str) -> Result<(String, Vec<String>), Error> {
        let first = self.streams.is_empty();
        let (mut rest, mut places) = (String::with_capacity(letter.len()), Vec::new());
        if letter.len() > MOST_LETTER {
            return Err(Error::Letter);
        }
        for line in letter.lines() {
            // A way for other things than sound and pictures would only be
            // one more thing that reads what a stranger sends.
            if line.starts_with("m=application") || line.contains('\r') {
                return Err(Error::Letter);
            }
            let named = ["a=ice-ufrag:", "a=ice-pwd:"];
            let name = named.iter().find_map(|kind| line.strip_prefix(kind));
            if name.is_some_and(|name| name.len() > MOST_NAME) {
                return Err(Error::Letter);
            }
            if let Some(place) = line.strip_prefix("a=")
                && place.starts_with("candidate:")
            {
                places.push(place.to_owned());
                continue;
            }
            if let Some(stream) = line.strip_prefix("a=ssrc:") {
                let stream = stream.split(' ').next().unwrap_or_default();
                if !self.streams.iter().any(|known| known == stream) {
                    if !first {
                        continue;
                    }
                    if self.streams.len() >= MOST_STREAMS {
                        return Err(Error::Letter);
                    }
                    self.streams.push(stream.to_owned());
                }
            }
            if let Some(group) = line.strip_prefix("a=ssrc-group:") {
                let mut named = group.split(' ').skip(1);
                if !named.all(|one| self.streams.iter().any(|known| known == one)) {
                    continue;
                }
            }
            rest.push_str(line);
            rest.push_str("\r\n");
        }
        Ok((rest, places))
    }

    fn look_at(&mut self, places: &[String]) {
        self.knocked.clear();
        self.early.clear();
        for place in places {
            self.there(place);
        }
    }

    /// This end can be reached at `address`. The line for the other side,
    /// unless it knows it already.
    pub fn here(&mut self, address: SocketAddr, place: Place) -> Option<String> {
        let found = match place {
            Place::Own => Candidate::host(address, "udp"),
            Place::Outside(own) => Candidate::server_reflexive(address, own, "udp"),
            Place::Server(own) => Candidate::relayed(address, own, "udp"),
        };
        let found = found.ok()?;
        let line = found.to_sdp_string();
        if let Some(anew) = &mut self.anew {
            if anew.contains(&found) {
                return None;
            }
            anew.push(found.clone());
            // On the way there was until now it does no harm, and may help.
            self.rtc.add_local_candidate(found);
            return Some(line);
        }
        self.rtc.add_local_candidate(found).map(|_| line)
    }

    /// The other side can be reached there. Takes only so many, and only
    /// what a call would use.
    pub fn there(&mut self, place: &str) -> bool {
        if place.len() > MOST_PLACE || self.places >= MOST_PLACES {
            return false;
        }
        let Ok(found) = Candidate::from_sdp_string(place) else {
            return false;
        };
        if found.proto() != Protocol::Udp || !may_be_called(found.addr()) {
            return false;
        }
        self.places += 1;
        self.rtc.add_remote_candidate(found);
        true
    }

    /// These bytes came from `from` at the own address `to`.
    ///
    /// # Errors
    /// The library gives up. What merely makes no sense is left out.
    pub fn hear(
        &mut self,
        now: Instant,
        from: SocketAddr,
        to: SocketAddr,
        bytes: &[u8],
    ) -> Result<(), Error> {
        let Ok(receive) = Receive::new(Protocol::Udp, from, to, bytes) else {
            return Ok(());
        };
        let input = Input::Receive(now, receive);
        self.now = now;
        if !self.rtc.accepts(&input) {
            // The other side may know that a way works a moment before this
            // one does. The first packet of the encryption would be lost then,
            // and is not sent again for a second.
            let first = bytes.first().is_some_and(|kind| (20..64).contains(kind));
            if first && self.knocked.contains(&from) && self.early.len() < MOST_EARLY {
                self.early.push_back((from, to, bytes.to_vec()));
            }
            return Ok(());
        }
        // A request names no sender in what it proves, so that whoever saw
        // one can send it again from anywhere, and each place would be
        // answered and looked at from then on.
        if is_request(bytes) && !self.knocked.contains(&from) {
            if self.knocked.len() >= MOST_KNOCKED || !may_be_called(from) {
                return Ok(());
            }
            self.knocked.push(from);
        }
        Ok(self.rtc.handle_input(input)?)
    }

    /// It is `now`.
    ///
    /// # Errors
    /// The library gives up.
    pub fn tick(&mut self, now: Instant) -> Result<(), Error> {
        self.now = now;
        Ok(self.rtc.handle_input(Input::Timeout(now))?)
    }

    /// Sends a packet of the own voice. `at` counts samples. Nothing goes out
    /// before the two ends have agreed.
    ///
    /// # Errors
    /// The library gives up.
    pub fn say(&mut self, now: Instant, at: u64, packet: &[u8]) -> Result<(), Error> {
        let Some((mid, pt)) = self.way(self.sound, |codec| codec == Codec::Opus) else {
            return Ok(());
        };
        let at = MediaTime::new(at, Frequency::FORTY_EIGHT_KHZ);
        let noted = self.until_note == 0 || self.often > 0;
        self.often = self.often.saturating_sub(1);
        self.until_note = if noted { 9 } else { self.until_note - 1 };
        let note = self.note;
        if let Some(mut writer) = self.rtc.writer(mid) {
            if noted {
                writer = writer.user_extension_value(note);
            }
            writer.write(pt, now, at, packet)?;
        }
        Ok(())
    }

    /// What the other side should know of this one. It travels with the
    /// voice, five times a second and at once when it changed.
    pub fn note(&mut self, note: Note) {
        if self.note != note {
            self.note = note;
            self.often = 4;
        }
    }

    /// Whether every packet of the voice takes the three before it along.
    pub fn repeat(&mut self, on: bool) {
        if let Some(mid) = self.sound {
            self.rtc.direct_api().set_red_send(mid, on);
        }
    }

    /// How both sides can code pictures, the best first; none before the two
    /// ends hear each other.
    #[must_use]
    pub fn codings(&mut self) -> Vec<Coding> {
        let Some(writer) = self.film.and_then(|mid| self.rtc.writer(mid)) else {
            return Vec::new();
        };
        let both: Vec<_> = writer
            .payload_params()
            .filter_map(|params| Coding::of(params.spec().codec))
            .collect();
        [Coding::Av1, Coding::H265, Coding::H264]
            .into_iter()
            .filter(|coding| both.contains(coding))
            .collect()
    }

    /// Sends one picture. `at` counts 1/90 000 s.
    ///
    /// # Errors
    /// The library gives up.
    pub fn show(
        &mut self,
        now: Instant,
        at: u64,
        coding: Coding,
        picture: &[u8],
    ) -> Result<(), Error> {
        let Some((mid, pt)) = self.way(self.film, |codec| Coding::of(codec) == Some(coding)) else {
            return Ok(());
        };
        let at = MediaTime::new(at, Frequency::NINETY_KHZ);
        if let Some(writer) = self.rtc.writer(mid) {
            writer.write(pt, now, at, picture)?;
        }
        Ok(())
    }

    /// Asks the other side for a picture that stands for itself.
    pub fn ask_fresh(&mut self) {
        if let Some(mut writer) = self.film.and_then(|mid| self.rtc.writer(mid))
            && writer.is_request_keyframe_possible(KeyframeRequestKind::Pli)
        {
            // It only fails where it was not possible.
            let _ = writer.request_keyframe(None, KeyframeRequestKind::Pli);
        }
    }

    /// How many bits a second this end would like to send at most.
    pub fn want(&mut self, bits: u64) {
        self.rtc
            .bwe()
            .set_bitrate(Bitrate::ZERO, Bitrate::from(bits));
    }

    /// Ends the line, and lets the other side know with what
    /// [`Wire::poll`] still sends.
    ///
    /// # Errors
    /// The library gives up.
    pub fn end(&mut self) -> Result<(), Error> {
        Ok(self.rtc.close()?)
    }

    fn way(&mut self, mid: Option<Mid>, suits: impl Fn(Codec) -> bool) -> Option<(Mid, Pt)> {
        let mid = mid?;
        let writer = self.rtc.writer(mid)?;
        let pt = writer
            .payload_params()
            .find(|params| suits(params.spec().codec))?
            .pt();
        Some((mid, pt))
    }

    /// What the line wants or brings next.
    ///
    /// # Errors
    /// The library gives up.
    pub fn poll(&mut self) -> Result<Happens, Error> {
        loop {
            if let Some(note) = self.theirs.take() {
                return Ok(Happens::Note(note));
            }
            if !self.rtc.is_alive() {
                return Ok(Happens::Over);
            }
            match self.rtc.poll_output()? {
                Output::Timeout(until) => {
                    if !self.hear_early()? {
                        return Ok(Happens::Wait(until));
                    }
                }
                Output::Transmit(packet) => {
                    return Ok(Happens::Send {
                        from: packet.source,
                        to: packet.destination,
                        bytes: packet.contents.into(),
                    });
                }
                Output::Event(event) => {
                    if let Some(happens) = self.sort(event) {
                        return Ok(happens);
                    }
                }
            }
        }
    }

    /// Takes one packet that came too early, if its way works by now.
    fn hear_early(&mut self) -> Result<bool, Error> {
        let Some((from, to, bytes)) = self.early.front() else {
            return Ok(false);
        };
        let Ok(receive) = Receive::new(Protocol::Udp, *from, *to, bytes) else {
            self.early.pop_front();
            return Ok(true);
        };
        let input = Input::Receive(self.now, receive);
        if !self.rtc.accepts(&input) {
            return Ok(false);
        }
        self.rtc.handle_input(input)?;
        self.early.pop_front();
        Ok(true)
    }

    fn sort(&mut self, event: Event) -> Option<Happens> {
        Some(match event {
            Event::Connected => Happens::Up,
            Event::IceConnectionStateChange(IceConnectionState::Disconnected) => Happens::Down,
            Event::IceConnectionStateChange(
                IceConnectionState::Connected | IceConnectionState::Completed,
            ) if self.rtc.is_connected() => Happens::Up,
            Event::MediaAdded(added) => {
                match added.kind {
                    MediaKind::Audio => self.sound = Some(added.mid),
                    MediaKind::Video => self.film = Some(added.mid),
                }
                return None;
            }
            Event::MediaData(data) if data.params.spec().codec == Codec::Opus => {
                self.theirs = data.ext_vals.user_values.get::<Note>().copied();
                Happens::Sound(Sound {
                    number: **data.seq_range.start() as u16,
                    at: data.time.rebase(Frequency::new(RATE)?).numer() as u32,
                    bytes: data.data,
                })
            }
            Event::MediaData(data) => Happens::Film(Film {
                coding: Coding::of(data.params.spec().codec)?,
                at: data.time.rebase(Frequency::NINETY_KHZ).numer(),
                fresh: data.is_keyframe(),
                follows: data.contiguous,
                bytes: data.data,
            }),
            Event::KeyframeRequest(_) => Happens::Fresh,
            Event::EgressBitrateEstimate(BweKind::Twcc {
                estimate: bitrate, ..
            }) => Happens::Room(bitrate.as_u64()),
            Event::PeerStats(stats) => Happens::Health(Health {
                trip: stats.rtt,
                loss: stats.egress_loss_fraction,
            }),
            Event::Closed => Happens::Over,
            // No letter asks for one, and no call needs one.
            Event::ChannelOpen(..) => {
                self.rtc.disconnect();
                Happens::Over
            }
            _ => return None,
        })
    }
}

/// Whether a call could be there at all. Known services live at the lower
/// ports, and no letter shall make this machine knock at them, at itself, or
/// at everybody around it.
fn may_be_called(address: SocketAddr) -> bool {
    let one = match address.ip().to_canonical() {
        IpAddr::V4(ip) => !ip.is_link_local() && (1..240).contains(&ip.octets()[0]),
        IpAddr::V6(ip) => !ip.is_unicast_link_local(),
    };
    let ip = address.ip().to_canonical();
    one && address.port() >= 1024 && !(ip.is_loopback() || ip.is_multicast() || ip.is_unspecified())
}

/// Whether this is a request of the kind that finds ways (RFC 8489).
fn is_request(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0, 1])
}

#[cfg(test)]
pub(crate) mod tests;
