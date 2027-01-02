//! A spoken message as a file: Opus in Ogg, one channel.
//!
//! Opus at a mean of 40 kbit/s in 20 ms frames, as many bits as each moment
//! needs: measured against the original, no more bits make a voice better
//! (PESQ 4.5 of 4.64), and five minutes take about 1.5 MB. The file is read
//! with a decoder that holds no unsafe code, as it may come from anybody.

use opus_decoder::OpusDecoder;

use crate::ogg;

/// Samples a second.
pub const RATE: u32 = 48_000;

/// The sound of a received file, if it is a whole and plain recording of at
/// most `most` samples. A packet that cannot be read is a moment of silence.
pub fn read(file: &[u8], most: usize) -> Option<Vec<i16>> {
    let stream = ogg::Stream::parse(file, 1).ok()?;
    if stream.length > most || stream.decoded > most + 2 * ogg::MAX_FRAMES {
        return None;
    }
    let mut decoder = OpusDecoder::new(RATE, 1).ok()?;
    let mut sound = Vec::with_capacity(stream.decoded);
    let mut frame = vec![0.0; ogg::MAX_FRAMES];
    for packet in (0..stream.packets()).map_while(|index| stream.packet(index)) {
        let length = ogg::duration(packet)?;
        let found = decoder.decode_float(packet, &mut frame, false);
        if !found.is_ok_and(|found| found == length) {
            frame[..length].fill(0.0);
            decoder.reset();
        }
        let gain = stream.gain * 32_767.0;
        sound.extend(frame[..length].iter().map(|x| (x * gain).round() as i16));
    }
    sound.drain(..stream.pre_skip.min(sound.len()));
    sound.truncate(stream.length);
    Some(sound)
}

// PLATFORM(browser): a page records nothing yet, so it has nothing to clean.
#[cfg(not(target_arch = "wasm32"))]
pub use native::{Recorder, write};

/// Writes nothing: a page has no recorder.
// PLATFORM(browser): as above, the other half.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn write(_: &[f32], _: u32) -> Option<Vec<u8>> {
    None
}

// PLATFORM(browser): the browser client records nothing yet, and its download
// stays small without the encoder and the network.
#[cfg(not(target_arch = "wasm32"))]
mod native {
    use opurs::{
        Application, Bitrate, Channels, Complexity, Encoder, RateControl, SampleRate, Signal,
    };

    use super::{RATE, ogg};
    use crate::denoise::{Denoiser, FRAME, Strength};
    use crate::loudness;
    use crate::resample::Resampler;

    /// Samples of an Opus frame: 20 ms.
    const PACKET: usize = 2 * FRAME;

    /// Writes a sound at 48 kHz as a file, at a mean of `bits` a second.
    /// Nothing if there is no sound.
    pub fn write(sound: &[f32], bits: u32) -> Option<Vec<u8>> {
        if sound.is_empty() {
            return None;
        }
        let mut encoder =
            Encoder::new(SampleRate::Hz48000, Channels::Mono, Application::Audio).ok()?;
        encoder.set_bitrate(Bitrate::try_from(bits).ok()?);
        encoder.set_rate_control(RateControl::Vbr);
        encoder.set_complexity(Complexity::try_from(10).ok()?);
        encoder.set_signal(Some(Signal::Voice));
        let skip = encoder.lookahead();
        let mut packets = vec![];
        let mut buffer = [0; 1500];
        let mut frame = [0.0; PACKET];
        // The encoder is `skip` samples late: silence pushes the end out.
        for from in (0..sound.len() + skip).step_by(PACKET) {
            let part = sound.get(from..).unwrap_or_default();
            let part = &part[..part.len().min(PACKET)];
            frame[..part.len()].copy_from_slice(part);
            frame[part.len()..].fill(0.0);
            let length = encoder.encode_float(&frame, &mut buffer).ok()?;
            packets.push(buffer[..length].to_vec());
        }
        Some(ogg::write(&packets, u16::try_from(skip).ok()?, sound.len()))
    }

    /// Takes in what a microphone hears and keeps the voice.
    pub struct Recorder {
        resampler: Option<Resampler>,
        denoiser: Denoiser,
        /// At 48 kHz, not yet a whole frame.
        waiting: Vec<f32>,
        sound: Vec<f32>,
        most: usize,
    }

    impl Recorder {
        /// For a microphone of this rate and at most `most` samples at 48 kHz.
        pub fn new(rate: u32, most: usize) -> Self {
            Self {
                resampler: (rate != RATE).then(|| Resampler::new(rate, RATE)),
                denoiser: Denoiser::new(Strength::Full),
                waiting: vec![],
                sound: vec![],
                most,
            }
        }

        /// Takes the next samples of one channel in.
        pub fn push(&mut self, heard: &[f32]) {
            match &mut self.resampler {
                Some(resampler) => resampler.run(heard, &mut self.waiting),
                None => self.waiting.extend_from_slice(heard),
            }
            self.clean();
        }

        fn clean(&mut self) {
            let (frames, _) = self.waiting.as_chunks_mut::<FRAME>();
            let done = frames.len() * FRAME;
            for frame in frames {
                if self.sound.len() < self.most + Denoiser::DELAY {
                    self.denoiser.run(frame);
                    self.sound.extend_from_slice(frame);
                }
            }
            self.waiting.drain(..done);
        }

        /// The clean sound so far.
        pub fn sound(&self) -> &[f32] {
            self.sound.get(Denoiser::DELAY..).unwrap_or_default()
        }

        /// Whether it holds as much as it may.
        pub fn full(&self) -> bool {
            self.sound().len() >= self.most
        }

        /// The whole recording, as loud as all the others.
        pub fn finish(mut self) -> Vec<f32> {
            let heard = self.sound.len() + self.waiting.len();
            self.waiting
                .resize(self.waiting.len() + Denoiser::DELAY + FRAME, 0.0);
            self.most += FRAME;
            self.clean();
            self.sound.truncate(heard + Denoiser::DELAY);
            self.sound.drain(..Denoiser::DELAY.min(self.sound.len()));
            self.sound.truncate(self.most - FRAME);
            loudness::settle(&mut self.sound);
            self.sound
        }
    }
}
