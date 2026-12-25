//! The soundtrack's performance: which recordings sound at one moment, and how
//! loud each is. Two bed voices cross-fade with equal power (a scene change in
//! 1.2 s, the lobby's next season in 5 s, the next piece's head under the tail
//! of the one before by the track's overlap), and a stinger ducks the bed
//! under it.
//!
//! The lobby plays lists. The desk remembers where each stood when something
//! else came between, a game or a journey, and goes on from there.
//!
//! Every build has this one. Nothing here plays, loads or reads a clock: a
//! player tells [`Desk::advance`] how far each voice's track is, and does what
//! [`Desk::voice`] then says. A native build mixes the files' samples
//! (`recorded`), a browser is handed whole tracks to play.
use super::track::{
    DUCK_BACK, DUCK_DOWN, DUCK_FLOOR, ENDING_FADE_IN, GAIN, LISTS, SCENE_FADE, SEASON_FADE,
    STINGER_FADE_IN, WORTH_GOING_ON,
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
    /// Where it starts, in seconds before its end; `None` is its head.
    pub from: Option<f32>,
    /// Its amplitude now.
    pub amplitude: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Voice {
    pub(super) track: Option<Track>,
    start: u32,
    from: Option<f32>,
    /// The envelope's position, 0 to 1.
    pub(super) level: f32,
    target: f32,
    /// Its change in a second.
    rate: f32,
    /// What follows it has already started under its tail.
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

/// A bed about to start: what, from where ([`Playing::from`]), and how long
/// it takes to come up.
#[derive(Clone, Copy, Debug)]
struct Entry {
    track: Track,
    from: Option<f32>,
    fade: f32,
}

/// The performance.
#[derive(Clone, Debug)]
pub struct Desk {
    pub(super) voices: [Voice; VOICES],
    starts: u32,
    /// What the last request asked for ([`Track::pieces`]).
    wanted: &'static [Track],
    /// A bed waiting for a voice to fall silent.
    pending: Option<Entry>,
    /// Where each of [`LISTS`] was left: the piece, and how much of it was to
    /// come.
    left: [Option<(Track, f32)>; LISTS.len()],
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
            wanted: &[],
            pending: None,
            left: [None; LISTS.len()],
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
        for (i, place) in places.into_iter().enumerate() {
            if place == Progress::Over {
                self.over(i);
            }
        }
        let wanted = Track::pieces(request.scene);
        if wanted != self.wanted {
            self.change(wanted, request.opening, places);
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
            from: voice.from,
            amplitude: voice.amplitude() * duck * GAIN,
        })
    }

    /// What voice `index` should go on with by itself if nobody asks before
    /// its track ends: a browser gives a tab in the background no frames.
    /// Nothing, if it is on its way out or its follower already plays.
    #[must_use]
    pub fn follower(&self, index: usize) -> Option<Track> {
        let voice = self.voices.get(index)?;
        voice
            .track
            .filter(|_| voice.target > 0.0 && !voice.handed)?
            .next()
    }

    /// Voice `index` went on with this track by itself.
    pub fn went_on(&mut self, index: usize, track: Track) {
        if let Some(voice) = self.voices.get_mut(index).filter(|voice| !voice.free()) {
            voice.track = Some(track);
        }
    }

    fn start(&mut self, index: usize, entry: Entry) {
        self.starts += 1;
        let voice = &mut self.voices[index];
        *voice = Voice {
            track: Some(entry.track),
            start: self.starts,
            from: entry.from,
            ..Voice::default()
        };
        voice.fade(1.0, entry.fade);
    }

    /// A track came to its end. A bed nobody handed over in time, because the
    /// player stood still for longer than the overlap, still goes on.
    fn over(&mut self, index: usize) {
        let next = self.follower(index);
        self.voices[index].stop();
        if let Some(track) = next {
            let entry = Entry {
                track,
                from: None,
                fade: SCENE_FADE,
            };
            self.start(index, entry);
        }
    }

    /// How a scene's music begins: where its list was left, or with the
    /// piece this day opens with.
    fn entry(&self, wanted: &'static [Track], opening: u8) -> Option<(Track, Option<f32>)> {
        let first = wanted.get(usize::from(opening) % wanted.len().max(1))?;
        let left = LISTS
            .iter()
            .position(|list| *list == wanted)
            .and_then(|list| self.left[list]);
        Some(match left {
            Some((track, left)) if left > WORTH_GOING_ON => (track, Some(left)),
            Some((track, _)) => (track.next().unwrap_or(track), None),
            None => (*first, None),
        })
    }

    /// The old bed fades out, and the new one in, or back up from where it
    /// stands if it is still fading out.
    fn change(&mut self, wanted: &'static [Track], opening: u8, places: [Progress; VOICES]) {
        let list = |pieces| LISTS.iter().position(|list| *list == pieces);
        let before = list(self.wanted);
        if let Some(before) = before {
            for (bed, place) in self.voices[..STINGER].iter().zip(places) {
                if let (Some(track), Progress::Left(left)) = (bed.track, place)
                    && self.wanted.contains(&track)
                    && !bed.handed
                    && left.is_finite()
                {
                    self.left[before] = Some((track, left));
                }
            }
        }
        let fade = if before.is_some() && list(wanted).is_some() {
            SEASON_FADE
        } else {
            SCENE_FADE
        };
        self.wanted = wanted;
        self.pending = None;
        let beds = &mut self.voices[..STINGER];
        let back = beds
            .iter()
            .position(|bed| bed.track.is_some_and(|t| wanted.contains(&t)) && !bed.handed);
        for (i, bed) in beds.iter_mut().enumerate() {
            if Some(i) == back {
                bed.fade(1.0, fade);
            } else if bed.handed {
                // It is in its last seconds, and gone when they are over.
                bed.rate = bed.rate.max(1.0 / fade);
            } else if !bed.free() {
                bed.fade(0.0, fade);
            }
        }
        if back.is_none() {
            self.pending = self.entry(wanted, opening).map(|(track, from)| Entry {
                track,
                from,
                fade: if track.overlap().is_some() {
                    fade
                } else {
                    ENDING_FADE_IN
                },
            });
        }
        if !wanted.contains(&Track::Combat) && !self.voices[STINGER].free() {
            self.voices[STINGER].fade(0.0, SCENE_FADE);
        }
    }

    fn start_pending(&mut self) {
        if let Some(entry) = self.pending
            && let Some(free) = self.voices[..STINGER].iter().position(Voice::free)
        {
            self.start(free, entry);
            self.pending = None;
        }
    }

    /// A bed near its end starts what follows it on the other voice: the next
    /// piece of its list, or its own head.
    fn hand_over(&mut self, places: [Progress; VOICES]) {
        for lead in 0..STINGER {
            let bed = self.voices[lead];
            let (Some(track), Progress::Left(left)) = (bed.track, places[lead]) else {
                continue;
            };
            let (Some(overlap), Some(next)) = (track.overlap(), track.next()) else {
                continue;
            };
            let other = 1 - lead;
            if bed.handed || bed.target <= 0.0 || left > overlap || !self.voices[other].free() {
                continue;
            }
            let entry = Entry {
                track: next,
                from: None,
                fade: overlap,
            };
            self.start(other, entry);
            self.voices[lead].fade(0.0, overlap);
            self.voices[lead].handed = true;
        }
    }

    /// A new stinger in the request plays over the table's bed.
    fn cue(&mut self, request: ScoreRequest) {
        let seen = self.stingers.replace(request.stingers);
        if seen.is_some_and(|seen| seen != request.stingers) && request.scene == Scene::Table {
            let entry = Entry {
                track: Track::stinger(request.stinger_epic),
                from: None,
                fade: STINGER_FADE_IN,
            };
            self.start(STINGER, entry);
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

    /// A desk whose tracks play in real time from their heads, each this long.
    struct Player {
        desk: Desk,
        starts: [u32; VOICES],
        left: [f32; VOICES],
        /// Every piece in the order they began, with where they began.
        heard: Vec<(Track, Option<f32>)>,
    }

    const LONG: f32 = 90.0;
    const FRAME: f32 = 1.0 / 60.0;

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // minutes
    fn steps(seconds: f32) -> usize {
        (seconds / FRAME).round() as usize
    }

    impl Player {
        fn new() -> Self {
            Self {
                desk: Desk::default(),
                starts: [0; VOICES],
                left: [0.0; VOICES],
                heard: Vec::new(),
            }
        }

        fn play(&mut self, request: ScoreRequest, seconds: f32) {
            for _ in 0..steps(seconds) {
                let places = self.left.map(|left| {
                    if left > 0.0 {
                        Progress::Left(left)
                    } else {
                        Progress::Over
                    }
                });
                self.desk.advance(request, FRAME, places);
                for i in 0..VOICES {
                    self.left[i] -= FRAME;
                    if let Some(playing) = self.desk.voice(i)
                        && playing.start != self.starts[i]
                    {
                        self.starts[i] = playing.start;
                        self.left[i] = playing.from.unwrap_or(LONG);
                        self.heard.push((playing.track, playing.from));
                    }
                }
            }
        }
    }

    /// A list goes round for as long as somebody listens: every piece in its
    /// turn, none twice in a row, and never a hole between two.
    #[test]
    fn a_list_goes_round_without_an_end_or_a_hole() {
        for (scene, list) in [
            (Scene::Lobby, LISTS[0]),
            (Scene::LobbyChristmas, LISTS[1]),
            (Scene::LobbyNewYear, LISTS[2]),
        ] {
            let mut player = Player::new();
            let request = ScoreRequest {
                opening: 1,
                ..at(scene)
            };
            player.play(request, SCENE_FADE);
            for _ in 0..(LONG as usize * 11 * 4) {
                player.play(request, 0.25);
                let power: f32 = (0..STINGER)
                    .filter_map(|i| player.desk.voice(i))
                    .map(|voice| (voice.amplitude / GAIN).powi(2))
                    .sum();
                assert!((power - 1.0).abs() < 0.02, "{scene:?}: {power}");
            }
            assert!(player.heard.len() > 10);
            for (i, (track, from)) in player.heard.iter().enumerate() {
                assert_eq!(*track, list[(i + 1) % list.len()], "{scene:?}");
                assert_eq!(*from, None);
            }
        }
    }

    #[test]
    fn no_piece_is_in_two_lists_or_follows_itself() {
        let all: Vec<Track> = LISTS.concat();
        for track in &all {
            assert_eq!(all.iter().filter(|other| *other == track).count(), 1);
            assert!(track.next().is_some_and(|next| next != *track), "{track:?}");
        }
        assert_eq!(Track::Combat.next(), Some(Track::Combat));
        assert_eq!(Track::Victory.next(), None);
    }

    /// A game in between: the lobby goes on where it was, unless hardly
    /// anything of the piece was left.
    #[test]
    fn the_lobby_goes_on_where_a_game_interrupted_it() {
        let mut player = Player::new();
        player.play(at(Scene::LobbyChristmas), 30.0);
        player.play(at(Scene::Table), 600.0);
        player.play(at(Scene::Victory), 5.0);
        player.play(at(Scene::LobbyChristmas), 3.0);
        let (track, from) = *player.heard.last().unwrap();
        assert_eq!(track, LISTS[1][0]);
        assert!((from.unwrap() - 60.0).abs() < 0.1, "{from:?}");
        // On to its last seconds, and away again.
        player.play(at(Scene::LobbyChristmas), 60.0 - 2.5 - WORTH_GOING_ON);
        player.play(at(Scene::Table), 5.0);
        player.play(at(Scene::LobbyChristmas), 3.0);
        assert_eq!(player.heard.last(), Some(&(LISTS[1][1], None)));
    }

    /// Midnight: the list that ends and the one that begins cross over slowly,
    /// with no hole and no jump, even while a piece hands over to the next.
    #[test]
    fn the_season_turns_in_a_slow_crossfade() {
        for before in [40.0, LONG - 2.0] {
            let mut player = Player::new();
            player.play(at(Scene::LobbyChristmas), before);
            let mut last = [0.0; VOICES];
            let level = |player: &Player| {
                [0, 1, 2].map(|i| player.desk.voice(i).map_or(0.0, |voice| voice.amplitude))
            };
            last.copy_from_slice(&level(&player));
            for _ in 0..steps(SEASON_FADE * 2.0 + 1.0) {
                player.play(at(Scene::LobbyNewYear), FRAME);
                let now = level(&player);
                for (a, b) in last.iter().zip(now) {
                    assert!((a - b).abs() < 0.03, "{last:?} {now:?}");
                }
                last = now;
            }
            assert_eq!(sounding(&player.desk), [LISTS[2][0]]);
        }
    }

    /// A tab in the background gets no frames: its player goes on by itself
    /// and says so afterwards. One that does not is taken on by the desk.
    #[test]
    fn a_player_nobody_asks_goes_on_by_itself() {
        let mut desk = Desk::default();
        run(&mut desk, at(Scene::LobbyChristmas), 2.0, [FAR; 3]);
        let list = LISTS[1];
        assert_eq!(desk.follower(0), Some(list[1]));
        assert_eq!(desk.follower(1), None);
        desk.went_on(0, list[1]);
        desk.went_on(0, list[2]);
        desk.went_on(1, list[2]);
        let start = desk.voice(0).unwrap().start;
        run(&mut desk, at(Scene::LobbyChristmas), 1.0, [FAR; 3]);
        assert_eq!(sounding(&desk), [list[2]]);
        assert_eq!(desk.voice(0).unwrap().start, start);
        // Handed over already: what follows it plays on the other voice.
        let tail = [Progress::Left(1.0), FAR, FAR];
        run(&mut desk, at(Scene::LobbyChristmas), 0.2, tail);
        assert_eq!(sounding(&desk), [list[2], list[3]]);
        assert_eq!(desk.follower(0), None);
        let mut late = Desk::default();
        run(&mut late, at(Scene::LobbyChristmas), 2.0, [FAR; 3]);
        late.advance(at(Scene::LobbyChristmas), FRAME, [Progress::Over, FAR, FAR]);
        assert_eq!(sounding(&late), [list[1]]);
    }
}
