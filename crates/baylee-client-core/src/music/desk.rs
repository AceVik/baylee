//! The soundtrack's performance: which recordings sound at one moment, and how
//! loud each is. Two bed voices cross-fade with equal power (a scene change in
//! 1.2 s, a loop's head under its own tail by the track's overlap), and a
//! stinger ducks the bed under it.
//!
//! Every build has this one. Nothing here plays, loads or reads a clock: a
//! player tells [`Desk::advance`] how far each voice's track is, and does what
//! [`Desk::voice`] then says. A native build mixes the files' samples
//! (`recorded`), a browser is handed whole tracks to play.
use super::track::{
    DUCK_BACK, DUCK_DOWN, DUCK_FLOOR, ENDING_FADE_IN, GAIN, SCENE_FADE, STINGER_FADE_IN,
};
use super::{Scene, ScoreRequest, Track};

/// Two beds, then the stinger.
pub const VOICES: usize = 3;
pub(super) const STINGER: usize = 2;

/// The safety knee the soundtrack ends in: linear up to 0.85 (−1.4 dBFS),
/// then bending towards full scale.
///
/// The beds stay below it (their sample peaks are −5.2 dBFS and lower, −2.3
/// after the gain); the call stinger alone peaks at −2.5 dBFS, +0.4 after the
/// gain, so its loudest moments bend there (364 of 432 000 frames in
/// `a_stinger_over_the_bed_stays_below_full_scale`).
#[must_use]
pub fn knee(x: f32) -> f32 {
    let over = x.abs() - 0.85;
    if over <= 0.0 {
        x
    } else {
        x.signum() * (0.85 + 0.15 * over / (0.15 + over))
    }
}

/// How far a voice's track is, as its player reports it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Progress {
    /// Not a sound of it yet: a browser is still fetching it.
    #[default]
    Coming,
    /// Sounding, this many seconds before its end.
    Left(f32),
    /// Played to its end.
    Over,
}

/// What a voice should be playing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Playing {
    /// The recording.
    pub track: Track,
    /// Differs for every start: the same track may start on a voice again.
    pub start: u32,
    /// Its amplitude now.
    pub amplitude: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Voice {
    pub(super) track: Option<Track>,
    start: u32,
    /// The envelope's position, 0 to 1.
    pub(super) level: f32,
    target: f32,
    /// Its change in a second.
    rate: f32,
    /// This looping voice has already started its own head under its tail.
    handed: bool,
}

impl Voice {
    fn fade(&mut self, target: f32, seconds: f32) {
        self.target = target;
        self.rate = 1.0 / seconds.max(1e-3);
    }

    fn stop(&mut self) {
        self.track = None;
        self.level = 0.0;
        self.target = 0.0;
    }

    pub(super) const fn free(&self) -> bool {
        self.track.is_none()
    }

    /// The equal-power amplitude its envelope stands at.
    pub(super) fn amplitude(&self) -> f32 {
        (self.level * std::f32::consts::FRAC_PI_2).sin()
    }
}

/// The performance.
#[derive(Clone, Debug)]
pub struct Desk {
    pub(super) voices: [Voice; VOICES],
    starts: u32,
    /// The bed the last request asked for.
    wanted: Option<Track>,
    /// A bed waiting for a voice to fall silent.
    pending: Option<Track>,
    /// The stinger counter last seen; `None` before the first request.
    stingers: Option<u8>,
    /// The bed's level under a stinger, 1 at rest.
    pub(super) duck: f32,
}

impl Default for Desk {
    fn default() -> Self {
        Self {
            voices: [Voice::default(); VOICES],
            starts: 0,
            wanted: None,
            pending: None,
            stingers: None,
            duck: 1.0,
        }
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

impl Desk {
    /// Moves `dt` seconds on, with each voice's track at `places`.
    pub fn advance(&mut self, request: ScoreRequest, dt: f32, places: [Progress; VOICES]) {
        for (voice, place) in self.voices.iter_mut().zip(places) {
            if place == Progress::Over {
                voice.stop();
            }
        }
        let wanted = Track::bed(request.scene);
        if wanted != self.wanted {
            self.change(wanted);
        }
        self.start_pending();
        self.hand_over(places);
        self.cue(request);

        // The duck: down fast while a stinger sounds, back slowly after.
        let stinger = self.voices[STINGER];
        let (target, seconds) = if !stinger.free() && stinger.target > 0.0 {
            (DUCK_FLOOR, DUCK_DOWN)
        } else {
            (1.0, DUCK_BACK)
        };
        self.duck = slew(self.duck, target, (1.0 - DUCK_FLOOR) * dt / seconds);
        for (voice, place) in self.voices.iter_mut().zip(places) {
            // A fade-in begins with the sound and not with the request.
            if place != Progress::Coming || voice.target <= 0.0 {
                voice.level = slew(voice.level, voice.target, voice.rate * dt);
            }
            if voice.level <= 0.0 && voice.target <= 0.0 {
                voice.stop();
            }
        }
    }

    /// Nothing sounds and nothing waits to.
    #[must_use]
    pub fn silent(&self) -> bool {
        self.voices.iter().all(Voice::free) && self.pending.is_none()
    }

    /// What voice `index` plays now; `None` is silence.
    #[must_use]
    pub fn voice(&self, index: usize) -> Option<Playing> {
        let voice = self.voices.get(index)?;
        let duck = if index == STINGER { 1.0 } else { self.duck };
        Some(Playing {
            track: voice.track?,
            start: voice.start,
            amplitude: voice.amplitude() * duck * GAIN,
        })
    }

    fn start(&mut self, index: usize, track: Track, fade: f32) {
        self.starts += 1;
        let voice = &mut self.voices[index];
        *voice = Voice {
            track: Some(track),
            start: self.starts,
            ..Voice::default()
        };
        voice.fade(1.0, fade);
    }

    /// The old bed fades out, and the new one in, or back up from where it
    /// stands if it is still fading out.
    fn change(&mut self, wanted: Option<Track>) {
        self.wanted = wanted;
        self.pending = None;
        let beds = &mut self.voices[..STINGER];
        let back = wanted.and_then(|track| {
            beds.iter()
                .position(|bed| bed.track == Some(track) && !bed.handed)
        });
        for (i, bed) in beds.iter_mut().enumerate() {
            if Some(i) == back {
                bed.fade(1.0, SCENE_FADE);
            } else if !bed.free() {
                bed.fade(0.0, SCENE_FADE);
            }
        }
        if back.is_none() {
            self.pending = wanted;
        }
        if wanted != Some(Track::Combat) && !self.voices[STINGER].free() {
            self.voices[STINGER].fade(0.0, SCENE_FADE);
        }
    }

    fn start_pending(&mut self) {
        let Some(track) = self.pending else {
            return;
        };
        if let Some(free) = self.voices[..STINGER].iter().position(Voice::free) {
            let fade = if track.overlap().is_some() {
                SCENE_FADE
            } else {
                ENDING_FADE_IN
            };
            self.start(free, track, fade);
            self.pending = None;
        }
    }

    /// A looping bed near its end starts its own head on the other voice.
    fn hand_over(&mut self, places: [Progress; VOICES]) {
        for lead in 0..STINGER {
            let bed = self.voices[lead];
            let (Some(track), Progress::Left(left)) = (bed.track, places[lead]) else {
                continue;
            };
            let Some(overlap) = track.overlap() else {
                continue;
            };
            let other = 1 - lead;
            if bed.handed || bed.target <= 0.0 || left > overlap || !self.voices[other].free() {
                continue;
            }
            self.start(other, track, overlap);
            self.voices[lead].fade(0.0, overlap);
            self.voices[lead].handed = true;
        }
    }

    /// A new stinger in the request plays over the table's bed.
    fn cue(&mut self, request: ScoreRequest) {
        let seen = self.stingers.replace(request.stingers);
        if seen.is_some_and(|seen| seen != request.stingers) && request.scene == Scene::Table {
            let track = Track::stinger(request.stinger_epic);
            self.start(STINGER, track, STINGER_FADE_IN);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAR: Progress = Progress::Left(60.0);

    fn at(scene: Scene) -> ScoreRequest {
        ScoreRequest {
            scene,
            ..ScoreRequest::default()
        }
    }

    /// Runs `seconds` in frames of a sixtieth, every voice at `places`.
    fn run(desk: &mut Desk, request: ScoreRequest, seconds: f32, places: [Progress; VOICES]) {
        let mut left = seconds;
        while left > 0.0 {
            desk.advance(request, 1.0 / 60.0, places);
            left -= 1.0 / 60.0;
        }
    }

    fn sounding(desk: &Desk) -> Vec<Track> {
        (0..VOICES)
            .filter_map(|i| desk.voice(i))
            .map(|v| v.track)
            .collect()
    }

    #[test]
    fn a_bed_waits_for_its_bytes_and_then_fades_in() {
        let mut desk = Desk::default();
        run(&mut desk, at(Scene::FrontDoor), 5.0, [Progress::Coming; 3]);
        let voice = desk.voice(0).unwrap();
        assert_eq!((voice.track, voice.amplitude), (Track::Title, 0.0));
        run(&mut desk, at(Scene::FrontDoor), SCENE_FADE + 0.1, [FAR; 3]);
        let voice = desk.voice(0).unwrap();
        assert!((voice.amplitude - GAIN).abs() < 1e-4, "{voice:?}");
        assert_eq!(voice.start, desk.voice(0).unwrap().start, "it goes on");
    }

    #[test]
    fn a_scene_change_keeps_the_power_and_ends_with_one_bed() {
        let mut desk = Desk::default();
        run(&mut desk, at(Scene::FrontDoor), 2.0, [FAR; 3]);
        run(&mut desk, at(Scene::Lobby), SCENE_FADE * 0.5, [FAR; 3]);
        assert_eq!(sounding(&desk), [Track::Title, Track::Lobby]);
        let power: f32 = (0..2)
            .map(|i| (desk.voice(i).unwrap().amplitude / GAIN).powi(2))
            .sum();
        assert!((power - 1.0).abs() < 0.05, "{power}");
        run(&mut desk, at(Scene::Lobby), SCENE_FADE, [FAR; 3]);
        assert_eq!(sounding(&desk), [Track::Lobby]);
        // The deck builder has the lobby's bed: nothing starts again.
        let start = desk.voice(1).unwrap().start;
        run(&mut desk, at(Scene::Build), 1.0, [FAR; 3]);
        assert_eq!(desk.voice(1).unwrap().start, start);
    }

    #[test]
    fn a_loop_brings_its_head_in_under_its_tail() {
        let mut desk = Desk::default();
        run(&mut desk, at(Scene::FrontDoor), 2.0, [FAR; 3]);
        let overlap = Track::Title.overlap().unwrap();
        let near = [
            Progress::Left(overlap + 0.1),
            Progress::Coming,
            Progress::Coming,
        ];
        run(&mut desk, at(Scene::FrontDoor), 0.1, near);
        assert_eq!(sounding(&desk), [Track::Title]);
        let tail = [Progress::Left(overlap - 0.1), FAR, Progress::Coming];
        run(&mut desk, at(Scene::FrontDoor), 0.5, tail);
        assert_eq!(sounding(&desk), [Track::Title, Track::Title]);
        assert_ne!(desk.voice(0).unwrap().start, desk.voice(1).unwrap().start);
        run(
            &mut desk,
            at(Scene::FrontDoor),
            0.1,
            [Progress::Over, FAR, FAR],
        );
        assert_eq!(desk.voice(0), None);
        assert_eq!(desk.voice(1).unwrap().track, Track::Title);
    }

    #[test]
    fn an_ending_plays_once_and_leaves_silence() {
        let mut desk = Desk::default();
        run(&mut desk, at(Scene::Table), 2.0, [FAR; 3]);
        run(&mut desk, at(Scene::Victory), 2.0, [FAR; 3]);
        assert_eq!(sounding(&desk), [Track::Victory]);
        run(&mut desk, at(Scene::Victory), 1.0, [Progress::Over; 3]);
        assert_eq!(sounding(&desk), []);
    }

    #[test]
    fn a_stinger_plays_over_the_table_alone_and_ducks_its_bed() {
        let asked = |scene, stingers| ScoreRequest {
            stingers,
            stinger_epic: true,
            ..at(scene)
        };
        let mut desk = Desk::default();
        // The first count seen is no stinger, and none plays in the lobby.
        run(&mut desk, asked(Scene::Lobby, 3), 2.0, [FAR; 3]);
        run(&mut desk, asked(Scene::Lobby, 4), 0.1, [FAR; 3]);
        assert_eq!(desk.voice(STINGER), None);
        run(&mut desk, asked(Scene::Table, 4), 3.0, [FAR; 3]);
        assert_eq!(desk.voice(STINGER), None);
        run(&mut desk, asked(Scene::Table, 5), 0.2, [FAR; 3]);
        assert_eq!(desk.voice(STINGER).unwrap().track, Track::StingerEpic);
        let bed = |desk: &Desk| (0..STINGER).find_map(|i| desk.voice(i)).unwrap().amplitude;
        assert!((bed(&desk) - GAIN * DUCK_FLOOR).abs() < 1e-3);
        run(
            &mut desk,
            asked(Scene::Table, 5),
            2.0,
            [FAR, FAR, Progress::Over],
        );
        assert_eq!(desk.voice(STINGER), None);
        assert!((bed(&desk) - GAIN).abs() < 1e-3);
    }
}
