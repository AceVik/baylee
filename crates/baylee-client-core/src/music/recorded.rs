//! The recorded soundtrack: Ogg-Opus files, embedded so the music plays
//! offline. Most are cut and levelled from the owner's AI-generated recordings;
//! the carols are arrangements of our own, played by our own program from
//! recorded instruments (`docs/legal/media.md` §"Music, effects and voice" and
//! §"The holidays in the lobby", `art/baylee/README.md`).
//!
//! [`Mixer`] is the performance of [`Desk`] in samples, a pure function of the
//! [`ScoreRequest`]s it is handed and the samples it renders. Nothing in it
//! reads a clock.
//!
//! The decoder (`opus-decoder`) allocates per packet, so the mixer never runs
//! on the audio thread: [`feed`] runs it on a worker of its own into a fixed
//! ring, and the audio thread only takes frames out of it. Offline renders
//! and tests run the same mixer inline (`Tune::with_control`).
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
// Sample counts below 2^24 and bounded amplitudes.
use super::desk::{Desk, Playing, Progress, VOICES, knee};
use super::{BLOCK, RATE, ScoreRequest, Track};
use opus_decoder::OpusDecoder;
use std::sync::OnceLock;

pub(super) mod feed;
use baylee_audio::ogg;

impl Track {
    /// Index just the requested bed on the decoder worker. Starting the title
    /// should not read and checksum every Adventure recording first.
    pub(crate) fn stream(self) -> &'static ogg::Stream<'static> {
        static LIBRARY: [OnceLock<ogg::Stream<'static>>; Track::ALL.len()] =
            [const { OnceLock::new() }; Track::ALL.len()];
        LIBRARY[self as usize].get_or_init(|| {
            // The files are ours and checked by the tests: a failure
            // here is a broken build, and plays a silent track.
            ogg::Stream::parse(self.bytes(), 2).unwrap_or_else(|_| ogg::Stream::silent())
        })
    }
}

/// One voice's recording as it is read: which start of the performance it
/// belongs to, and its place in the file.
struct Reel {
    playing: Option<(Track, u32)>,
    decoder: Option<OpusDecoder>,
    pcm: Box<[f32]>,
    pcm_len: usize,
    pcm_at: usize,
    packet: usize,
    skip: usize,
    /// Samples per channel given out since the head.
    played: usize,
    /// Its amplitude after the last block.
    amplitude: f32,
}

impl Reel {
    fn new() -> Self {
        Self {
            playing: None,
            decoder: OpusDecoder::new(RATE, 2).ok(),
            pcm: vec![0.0; ogg::MAX_FRAMES * 2].into_boxed_slice(),
            pcm_len: 0,
            pcm_at: 0,
            packet: 0,
            skip: 0,
            played: 0,
            amplitude: 0.0,
        }
    }

    /// Reads a track from its head, or from this many seconds before its end.
    fn start(&mut self, track: Track, start: u32, from: Option<f32>) {
        if let Some(decoder) = &mut self.decoder {
            decoder.reset();
        }
        self.playing = Some((track, start));
        self.pcm_len = 0;
        self.pcm_at = 0;
        let stream = track.stream();
        self.played = from.map_or(0, |left| {
            stream.length.saturating_sub((left * RATE as f32) as usize)
        });
        (self.packet, self.skip) = stream.seek(self.played);
        self.amplitude = 0.0;
    }

    /// How far its track is. The files are at hand, so none is ever coming.
    fn progress(&self) -> Progress {
        let left = |(track, _): (Track, u32)| track.stream().length - self.played;
        match self.playing.map(left) {
            Some(0) => Progress::Over,
            Some(left) => Progress::Left(left as f32 / RATE as f32),
            None => Progress::Left(f32::INFINITY),
        }
    }

    /// The next decoded frame of its track, `None` at its end.
    fn next(&mut self) -> Option<[f32; 2]> {
        let stream = self.playing?.0.stream();
        loop {
            if self.played >= stream.length {
                return None;
            }
            if self.pcm_at < self.pcm_len {
                let at = self.pcm_at * 2;
                self.pcm_at += 1;
                if self.skip > 0 {
                    self.skip -= 1;
                    continue;
                }
                self.played += 1;
                return Some([self.pcm[at] * stream.gain, self.pcm[at + 1] * stream.gain]);
            }
            let packet = stream.packet(self.packet)?;
            self.packet += 1;
            let decoder = self.decoder.as_mut()?;
            self.pcm_len = decoder.decode_float(packet, &mut self.pcm, false).ok()?;
            self.pcm_at = 0;
        }
    }

    /// Adds what the desk says of this voice to `out`, its amplitude moving
    /// evenly from where the last block left it.
    fn render(&mut self, wanted: Option<Playing>, out: &mut [[f32; 2]]) {
        if let Some(wanted) = wanted
            && self.playing.map(|(_, start)| start) != Some(wanted.start)
        {
            self.start(wanted.track, wanted.start, wanted.from);
        }
        let from = self.amplitude;
        self.amplitude = wanted.map_or(0.0, |wanted| wanted.amplitude);
        let step = (self.amplitude - from) / out.len() as f32;
        for (i, frame) in out.iter_mut().enumerate() {
            let Some(sample) = self.next() else {
                // A damaged file ends here too, and the desk moves on.
                self.played = self.playing.map_or(0, |(track, _)| track.stream().length);
                break;
            };
            let gain = from + step * (i + 1) as f32;
            frame[0] += sample[0] * gain;
            frame[1] += sample[1] * gain;
        }
        if wanted.is_none() {
            self.playing = None;
        }
    }
}

/// The recorded performance: what [`Desk`] says, in samples.
pub(crate) struct Mixer {
    desk: Desk,
    reels: [Reel; VOICES],
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

impl Mixer {
    /// Silent, with every voice and buffer allocated.
    pub(crate) fn new() -> Self {
        Self {
            desk: Desk::default(),
            reels: [Reel::new(), Reel::new(), Reel::new()],
        }
    }

    /// Nothing sounds and nothing waits to.
    pub(crate) fn silent(&self) -> bool {
        self.desk.silent() && self.reels.iter().all(|reel| reel.playing.is_none())
    }

    /// Renders the next frames for `request` into `out` (overwritten),
    /// at most [`BLOCK`] at a time.
    pub(crate) fn render(&mut self, request: ScoreRequest, out: &mut [[f32; 2]]) {
        for chunk in out.chunks_mut(BLOCK) {
            self.block(request, chunk);
        }
    }

    fn block(&mut self, request: ScoreRequest, out: &mut [[f32; 2]]) {
        out.fill([0.0; 2]);
        let progress = self.reels.each_ref().map(Reel::progress);
        self.desk
            .advance(request, out.len() as f32 / RATE as f32, progress);
        for (i, reel) in self.reels.iter_mut().enumerate() {
            reel.render(self.desk.voice(i), out);
        }
        for frame in out.iter_mut() {
            for sample in frame {
                *sample = knee(*sample);
            }
        }
    }
}

#[cfg(test)]
mod tests;
