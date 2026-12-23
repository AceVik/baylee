//! The recorded soundtrack: Ogg-Opus files, cut
//! and levelled from the owner's AI-generated recordings (`docs/legal.md` §5,
//! `art/baylee/README.md`), embedded so the music plays offline.
//!
//! [`Mixer`] is the whole performance, a pure function of the
//! [`ScoreRequest`]s it is handed and the samples it renders: two bed voices
//! that cross-fade with equal power (a scene change ≈ 1.2 s, a loop's head
//! under its own tail by the track's overlap), one stinger voice, and the
//! bed's duck under it. Nothing in it reads a clock.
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
use super::track::{
    DUCK_BACK, DUCK_DOWN, DUCK_FLOOR, ENDING_FADE_IN, GAIN, SCENE_FADE, STINGER_FADE_IN,
};
use super::{BLOCK, RATE, Scene, ScoreRequest, Track};
use opus_decoder::OpusDecoder;
use std::sync::OnceLock;

pub(super) mod feed;
pub(crate) mod ogg;

/// The safety knee the soundtrack ends in: linear up to 0.85 (−1.4 dBFS),
/// then bending towards full scale.
///
/// The beds stay below it (their sample peaks are −5.2 dBFS and lower, −2.3
/// after the gain); the call stinger alone peaks at −2.5 dBFS, +0.4 after the
/// gain, so its loudest moments bend there (364 of 432 000 frames in
/// `a_stinger_over_the_bed_stays_below_full_scale`).
fn knee(x: f32) -> f32 {
    let over = x.abs() - 0.85;
    if over <= 0.0 {
        x
    } else {
        x.signum() * (0.85 + 0.15 * over / (0.15 + over))
    }
}

/// Moves `level` towards `target` by at most `step`, never past it.
fn slew(level: f32, target: f32, step: f32) -> f32 {
    if level < target {
        (level + step).min(target)
    } else {
        (level - step).max(target)
    }
}

impl Track {
    /// Index just the requested bed on the decoder worker. Starting the title
    /// should not read and checksum every Adventure recording first.
    pub(crate) fn stream(self) -> &'static ogg::Stream<'static> {
        static LIBRARY: [OnceLock<ogg::Stream<'static>>; Track::ALL.len()] =
            [const { OnceLock::new() }; Track::ALL.len()];
        LIBRARY[self as usize].get_or_init(|| {
            // The files are ours and checked by the tests: a failure
            // here is a broken build, and plays a silent track.
            ogg::Stream::parse(self.bytes()).unwrap_or_else(|_| ogg::Stream::silent())
        })
    }
}

/// One decoding voice: a track, its place in it, and its gain envelope.
pub(crate) struct Voice {
    track: Option<Track>,
    decoder: Option<OpusDecoder>,
    pcm: Box<[f32]>,
    pcm_len: usize,
    pcm_at: usize,
    packet: usize,
    skip: usize,
    /// Samples per channel given out since the head.
    played: usize,
    /// The envelope's position, 0 to 1; its amplitude is `sin(level·π/2)`.
    level: f32,
    target: f32,
    step: f32,
    /// This looping voice has already started its own head under its tail.
    handed: bool,
}

impl Voice {
    fn new() -> Self {
        Self {
            track: None,
            decoder: OpusDecoder::new(RATE, 2).ok(),
            pcm: vec![0.0; ogg::MAX_FRAMES * 2].into_boxed_slice(),
            pcm_len: 0,
            pcm_at: 0,
            packet: 0,
            skip: 0,
            played: 0,
            level: 0.0,
            target: 0.0,
            step: 0.0,
            handed: false,
        }
    }

    /// Starts a track from its head, fading in over `fade` seconds.
    fn start(&mut self, track: Track, fade: f32) {
        if let Some(decoder) = &mut self.decoder {
            decoder.reset();
        }
        self.track = Some(track);
        self.pcm_len = 0;
        self.pcm_at = 0;
        self.packet = 0;
        self.skip = track.stream().pre_skip;
        self.played = 0;
        self.level = 0.0;
        self.handed = false;
        self.fade(1.0, fade);
    }

    /// Moves the envelope towards `target` over `seconds` for a full swing.
    fn fade(&mut self, target: f32, seconds: f32) {
        self.target = target;
        self.step = 1.0 / (seconds.max(1e-3) * RATE as f32);
    }

    const fn free(&self) -> bool {
        self.track.is_none()
    }

    fn stop(&mut self) {
        self.track = None;
        self.level = 0.0;
        self.target = 0.0;
    }

    /// The next decoded frame of its track, `None` at its end.
    fn next(&mut self) -> Option<[f32; 2]> {
        let stream = self.track?.stream();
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

    /// Adds this voice, enveloped, to `out`.
    fn render(&mut self, out: &mut [[f32; 2]], weight: impl Fn(usize) -> f32) {
        if self.free() {
            return;
        }
        for (i, frame) in out.iter_mut().enumerate() {
            self.level = slew(self.level, self.target, self.step);
            let Some(sample) = self.next() else {
                self.stop();
                return;
            };
            let gain = (self.level * std::f32::consts::FRAC_PI_2).sin() * weight(i);
            frame[0] += sample[0] * gain;
            frame[1] += sample[1] * gain;
            if self.level <= 0.0 && self.target <= 0.0 {
                self.stop();
                return;
            }
        }
    }
}

/// The recorded performance: two bed voices, one stinger voice and the duck.
pub(crate) struct Mixer {
    beds: [Voice; 2],
    stinger: Voice,
    /// The bed the last request asked for.
    wanted: Option<Track>,
    /// A bed waiting for a voice to fall silent.
    pending: Option<Track>,
    /// The stinger counter last seen; `None` before the first request.
    stingers: Option<u8>,
    /// The bed's duck under a stinger, 1 at rest, per sample.
    duck: Box<[f32]>,
    duck_level: f32,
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
            beds: [Voice::new(), Voice::new()],
            stinger: Voice::new(),
            wanted: None,
            pending: None,
            stingers: None,
            duck: vec![1.0; BLOCK].into_boxed_slice(),
            duck_level: 1.0,
        }
    }

    /// Nothing sounds and nothing waits to.
    pub(crate) fn silent(&self) -> bool {
        self.beds.iter().all(Voice::free) && self.stinger.free() && self.pending.is_none()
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
        let wanted = Track::bed(request.scene);
        if wanted != self.wanted {
            self.change(wanted);
        }
        self.start_pending();
        self.hand_over();
        self.cue(request);
        // The duck: down fast while a stinger sounds, back slowly after.
        let ducking = !self.stinger.free() && self.stinger.target > 0.0;
        let (target, step) = if ducking {
            (DUCK_FLOOR, (1.0 - DUCK_FLOOR) / (DUCK_DOWN * RATE as f32))
        } else {
            (1.0, (1.0 - DUCK_FLOOR) / (DUCK_BACK * RATE as f32))
        };
        for duck in &mut self.duck[..out.len()] {
            self.duck_level = slew(self.duck_level, target, step);
            *duck = self.duck_level;
        }
        let duck = &self.duck;
        for bed in &mut self.beds {
            bed.render(out, |i| duck[i]);
        }
        self.stinger.render(out, |_| 1.0);
        for frame in out.iter_mut() {
            for sample in frame {
                *sample = knee(*sample * GAIN);
            }
        }
    }

    /// A new bed is wanted: the old fades out, and the new one fades in, or
    /// fades back up from where it stands if it is still fading out.
    fn change(&mut self, wanted: Option<Track>) {
        self.wanted = wanted;
        self.pending = None;
        let back = wanted.and_then(|track| {
            self.beds
                .iter()
                .position(|bed| bed.track == Some(track) && !bed.handed)
        });
        for (i, bed) in self.beds.iter_mut().enumerate() {
            if Some(i) == back {
                bed.fade(1.0, SCENE_FADE);
            } else if !bed.free() {
                bed.fade(0.0, SCENE_FADE);
            }
        }
        if back.is_none() {
            self.pending = wanted;
        }
        if wanted != Some(Track::Combat) && !self.stinger.free() {
            self.stinger.fade(0.0, SCENE_FADE);
        }
    }

    /// Starts the waiting bed on the first silent voice.
    fn start_pending(&mut self) {
        let Some(track) = self.pending else {
            return;
        };
        if let Some(bed) = self.beds.iter_mut().find(|bed| bed.free()) {
            let fade = if track.overlap().is_some() {
                SCENE_FADE
            } else {
                ENDING_FADE_IN
            };
            bed.start(track, fade);
            self.pending = None;
        }
    }

    /// A looping bed near its end starts its own head on the other voice.
    fn hand_over(&mut self) {
        for lead in 0..2 {
            let bed = &self.beds[lead];
            let Some(track) = bed.track else {
                continue;
            };
            let Some(overlap) = track.overlap() else {
                continue;
            };
            let length = track.stream().length;
            let overlap_frames = (overlap * RATE as f32) as usize;
            if bed.handed || bed.target <= 0.0 || bed.played + overlap_frames < length {
                continue;
            }
            let other = 1 - lead;
            if !self.beds[other].free() {
                continue;
            }
            self.beds[other].start(track, overlap);
            self.beds[lead].fade(0.0, overlap);
            self.beds[lead].handed = true;
        }
    }

    /// A new stinger in the request plays over the table's bed.
    fn cue(&mut self, request: ScoreRequest) {
        let seen = self.stingers.replace(request.stingers);
        if seen.is_none_or(|seen| seen == request.stingers) {
            return;
        }
        if request.scene == Scene::Table {
            self.stinger
                .start(Track::stinger(request.stinger_epic), STINGER_FADE_IN);
        }
    }
}

#[cfg(test)]
mod tests;
