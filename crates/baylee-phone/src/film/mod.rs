//! The pictures of a call, both ways.
//!
//! | What | Where |
//! | --- | --- |
//! | What the call's thread has to do with them | [`Films`] |
//! | The own camera's thread: sees, decides and codes | `lens` |
//! | A camera, real or made up | [`eye`] |
//! | A camera that was mounted another way | `upright` |
//!
//! The camera's thread looks at how the line does before each picture, and
//! gives the coded ones to the call's. What comes from the other side goes
//! from the call's thread straight to the process that reads it, and the game
//! takes the pictures from there when it draws. So nothing large is ever
//! waited for where the sound is.

pub mod eye;
mod lens;
mod upright;

use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use baylee_call::film::ladder::Ladder;
use baylee_call::ring::Stage;
use baylee_call::talk::{Sight, State, Talk};
use baylee_call::wire::{Coding, Film};
pub use baylee_camera::Refused;
pub use baylee_video::apart::{Picture, Place};
use baylee_video::{Codec, apart::Scene};

use crate::desk::Word;
use eye::Open;

/// What the camera's pictures may weigh until the line is known.
const FIRST: u64 = 600_000;
/// How often the process that reads pictures is started in a call: one that
/// keeps breaking is not worth it, whoever's fault that is.
const STARTS: u8 = 4;
/// How long both sides may seem to have no coding in common, as they do until
/// each has said what it can.
const UNSAID: Duration = Duration::from_secs(1);
/// What nobody saw come for so long is not on its way any more.
const QUIET: Duration = Duration::from_secs(2);

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A camera of this machine, by the name that [`Order::Through`] takes.
///
/// [`Order::Through`]: crate::Order::Through
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// The same after a restart.
    pub id: String,
    /// What the system calls it.
    pub name: String,
}

/// The cameras there are. Switches none on, but a system may take its time.
#[must_use]
pub fn cameras() -> Vec<Named> {
    let all = baylee_camera::list().into_iter();
    let named = |camera: baylee_camera::Camera| Named {
        id: camera.id,
        name: camera.name,
    };
    all.map(named).collect()
}

/// How a call gets and shows its pictures.
#[derive(Clone)]
pub struct Cinema {
    /// Opens a camera.
    pub open: Open,
    /// Where the other side's pictures are read.
    pub place: Place,
}

impl Cinema {
    /// How pictures can be coded that this machine reads, the smallest first.
    pub(crate) fn codings(&self) -> Vec<Coding> {
        let all = Scene::reads(self.place).into_iter();
        all.map(|codec| match codec {
            Codec::Av1 => Coding::Av1,
            Codec::H265 => Coding::H265,
            Codec::H264 => Coding::H264,
        })
        .collect()
    }
}

const fn codec(coding: Coding) -> Codec {
    match coding {
        Coding::Av1 => Codec::Av1,
        Coding::H265 => Codec::H265,
        Coding::H264 => Codec::H264,
    }
}

/// Pictures on the line in the last second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flow {
    /// Pixels in a line and lines.
    pub size: (u32, u32),
    /// Pictures a second.
    pub rate: f32,
    /// Bits a second.
    pub bits: u32,
}

/// Why there is no picture of one's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Without {
    /// The camera.
    Camera(Refused),
    /// Nothing here makes what the other side can read.
    Coder,
}

/// How the pictures do.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shown {
    /// The own camera is on, or on its way.
    pub on: bool,
    /// It was given up, and why: one that comes back is not switched on again
    /// before the player asks for it.
    pub without: Option<Without>,
    /// The line has room for the voice only, so the own pictures rest.
    pub rests: bool,
    /// The own pictures.
    pub goes: Option<Flow>,
    /// The other side's.
    pub comes: Option<Flow>,
    /// How long the last own one took to make, waiting for the card included.
    pub took: Duration,
}

/// Counts pictures, a second at a time.
#[derive(Default)]
struct Meter {
    since: Option<Instant>,
    count: u32,
    bytes: usize,
    size: (u32, u32),
    flow: Option<Flow>,
}

impl Meter {
    fn add(&mut self, now: Instant, bytes: usize, size: (u32, u32)) {
        let since = *self.since.get_or_insert(now);
        let passed = now.saturating_duration_since(since);
        if passed > QUIET {
            *self = Self::default();
            return self.add(now, bytes, size);
        }
        if passed >= Duration::from_secs(1) {
            let seconds = passed.as_secs_f32();
            self.flow = Some(Flow {
                size,
                rate: f32::from(u16::try_from(self.count).unwrap_or(u16::MAX)) / seconds,
                bits: (self.bytes as f64 * 8. / f64::from(seconds)) as u32,
            });
            (self.since, self.count, self.bytes) = (Some(now), 0, 0);
        }
        self.size = size;
        self.count += 1;
        self.bytes += bytes;
    }

    fn flow(&self, now: Instant) -> Option<Flow> {
        let since = self.since?;
        let lately = now.saturating_duration_since(since) <= QUIET;
        self.flow.filter(|_| lately)
    }
}

/// What the camera's thread keeps from one start of the camera to the next of
/// the same call.
#[derive(Default)]
struct Kept {
    /// How large the pictures are, and in which coding.
    ladder: Option<(Coding, Ladder)>,
    /// How long the last one took to make.
    busy: Duration,
    /// The number after the last one.
    next: u32,
    meter: Meter,
}

/// What the call's thread and the camera's say to each other.
#[derive(Default)]
#[expect(clippy::struct_excessive_bools, reason = "each holds on its own")]
struct Said {
    /// The camera is to be switched off.
    over: bool,
    /// How the line is, while both sides hear each other.
    state: Option<State>,
    /// How both sides can code pictures.
    codings: Vec<Coding>,
    /// The other side misses something, or everything.
    mend: bool,
    anew: bool,
    gone: Option<Refused>,
    uncoded: bool,
    rests: bool,
}

/// A camera that is on, or about to be.
struct Running {
    said: Arc<Mutex<Said>>,
    thread: JoinHandle<()>,
}

impl Running {
    fn stop(self) -> JoinHandle<()> {
        lock(&self.said).over = true;
        self.thread
    }
}

/// One's own newest picture, small.
#[derive(Default)]
struct Mirror {
    picture: Option<Picture>,
    spare: Option<Vec<u8>>,
}

/// The other side's pictures.
#[derive(Default)]
struct Stand {
    scene: Option<Scene>,
    /// Which call, or which try, a scene is started for.
    turn: u32,
    /// How large the game shows them, in pixels; nothing when nobody looks.
    room: (u32, u32),
    /// What the scene was told of it.
    told: (u32, u32),
    /// How large the last one was.
    size: (u32, u32),
}

/// What the game takes from here for its own pictures.
#[derive(Default)]
pub(crate) struct Glass {
    mirror: Mutex<Mirror>,
    stand: Mutex<Stand>,
}

impl Glass {
    /// The other side's picture that is to be seen now, if it is another one.
    pub(crate) fn theirs(&self, old: Option<Vec<u8>>) -> Option<Picture> {
        let mut stand = lock(&self.stand);
        let picture = stand.scene.as_ref()?.picture(Instant::now(), old)?;
        stand.size = picture.size;
        Some(picture)
    }

    /// One's own newest picture, if it is another one.
    pub(crate) fn own(&self, old: Option<Vec<u8>>) -> Option<Picture> {
        let mut mirror = lock(&self.mirror);
        mirror.spare = old.or_else(|| mirror.spare.take());
        mirror.picture.take()
    }

    /// The other side's picture takes so many pixels here.
    pub(crate) fn room(&self, room: (u32, u32)) {
        let mut stand = lock(&self.stand);
        stand.room = room;
        let (now, want) = (stand.told.0, room.0);
        // A picture made for about as many stays as it is.
        let fits = want * 20 <= now * 21 && want * 3 >= now * 2;
        if want > 0 && !fits {
            stand.told = room;
            if let Some(scene) = &stand.scene {
                scene.room(room);
            }
        }
    }
}

/// The pictures of the calls at one end, as their thread has them.
pub(crate) struct Films {
    cinema: Cinema,
    words: Sender<Word>,
    glass: Arc<Glass>,
    /// The player wants to be seen, through this camera.
    wanted: bool,
    id: Option<String>,
    /// Why it was given up, and since when nothing codes its pictures.
    without: Option<Without>,
    unsaid: Option<Instant>,
    /// There is a call in which that may be.
    may: bool,
    /// What its pictures would like to weigh, and what the line was told.
    /// Nothing while there are none: the other side hears that as well.
    bits: u64,
    told: Option<u64>,
    running: Option<Running>,
    /// The last camera, which the next one waits for.
    before: Option<JoinHandle<()>>,
    kept: Arc<Mutex<Kept>>,
    /// What the times of this call's pictures count from.
    began: Instant,
    comes: Meter,
    starts: u8,
    /// A scene is on its way.
    awaits: bool,
}

impl Films {
    pub(crate) fn new(cinema: Cinema, words: Sender<Word>, glass: Arc<Glass>) -> Self {
        Self {
            cinema,
            words,
            glass,
            wanted: false,
            id: None,
            without: None,
            unsaid: None,
            may: false,
            bits: FIRST,
            told: None,
            running: None,
            before: None,
            kept: Arc::default(),
            began: Instant::now(),
            comes: Meter::default(),
            starts: 0,
            awaits: false,
        }
    }

    /// Switches the camera on or off.
    pub(crate) fn want(&mut self, talk: &mut Talk, wanted: bool) {
        if wanted {
            (self.without, self.unsaid) = (None, None);
        }
        if self.wanted != wanted {
            self.wanted = wanted;
            self.turn();
            self.tell(talk, wanted);
        }
    }

    /// Tells the line whether there are own pictures, and what they weigh.
    fn tell(&mut self, talk: &mut Talk, there: bool) {
        let told = there.then_some(self.bits);
        if self.told != told {
            self.told = told;
            talk.film(told);
        }
    }

    /// Looks through this camera from now on; none is the system's first.
    pub(crate) fn through(&mut self, id: Option<String>) {
        if self.id != id {
            self.id = id;
            self.stop();
            self.turn();
        }
    }

    /// The call stands here now.
    pub(crate) fn stage(&mut self, talk: &mut Talk, stage: Option<Stage>) {
        // A ring that nobody has taken switches no camera on.
        self.may = stage.is_some_and(|stage| stage != Stage::Ringing);
        match stage {
            None => self.clear(talk),
            Some(Stage::Mending) => self.lost(),
            Some(_) => {}
        }
        self.turn();
    }

    /// The call is over: nobody is seen in the next one without wanting it.
    fn clear(&mut self, talk: &mut Talk) {
        self.wanted = false;
        self.without = None;
        self.bits = FIRST;
        self.tell(talk, false);
        self.leave();
        self.kept = Arc::default();
        self.began = Instant::now();
        self.comes = Meter::default();
        self.starts = 0;
    }

    /// Ends the process that reads the other side's pictures.
    fn leave(&mut self) {
        let mut stand = lock(&self.glass.stand);
        stand.turn = stand.turn.wrapping_add(1);
        stand.scene = None;
        self.awaits = false;
    }

    fn stop(&mut self) {
        if let Some(running) = self.running.take() {
            self.before = Some(running.stop());
            lock(&self.glass.mirror).picture = None;
        }
    }

    fn turn(&mut self) {
        let on = self.wanted && self.may;
        if !on {
            self.stop();
        } else if self.running.is_none() {
            let said = Arc::<Mutex<Said>>::default();
            let lens = lens::Lens {
                said: said.clone(),
                kept: self.kept.clone(),
                glass: self.glass.clone(),
                words: self.words.clone(),
                open: self.cinema.open.clone(),
                id: self.id.clone(),
                began: self.began,
            };
            let before = self.before.take();
            let run = move || {
                // Two at once would find the camera in use.
                if let Some(before) = before {
                    let _ = before.join();
                }
                lens.run();
            };
            let thread = std::thread::Builder::new().name("call camera".into());
            self.running = thread
                .spawn(run)
                .ok()
                .map(|thread| Running { said, thread });
        }
    }

    /// The camera's pictures would like so many bits a second.
    pub(crate) fn wants(&mut self, talk: &mut Talk, bits: u64) {
        self.bits = bits;
        if self.told.is_some() {
            self.tell(talk, true);
        }
    }

    /// The other side asks for a picture that it can read.
    pub(crate) fn fresh(&self) {
        if let Some(running) = &self.running {
            lock(&running.said).mend = true;
        }
    }

    /// A picture did not go out.
    pub(crate) fn lost(&self) {
        if let Some(running) = &self.running {
            lock(&running.said).anew = true;
        }
    }

    /// A picture of the other side came.
    pub(crate) fn came(&mut self, now: Instant, talk: &mut Talk, film: &Film) {
        let stand = lock(&self.glass.stand);
        self.comes.add(now, film.bytes.len(), stand.size);
        if let Some(scene) = &stand.scene {
            scene.push(codec(film.coding), film.at, &film.bytes);
            ask(now, talk, scene);
        }
    }

    /// Looks after both ways, some times a second.
    pub(crate) fn tick(&mut self, now: Instant, talk: &mut Talk) -> Shown {
        let state = talk.state();
        let talks = talk.stage() == Some(Stage::Talking);
        let mut rests = false;
        if let Some(running) = &self.running {
            let codings = if talks { talk.codings() } else { Vec::new() };
            let mut said = lock(&running.said);
            (said.state, said.codings) = (state.filter(|_| talks), codings);
            rests = said.rests;
            let (gone, uncoded) = (said.gone, said.uncoded);
            drop(said);
            self.unsaid = uncoded.then(|| self.unsaid.unwrap_or(now));
            let since = self.unsaid.unwrap_or(now);
            let uncoded = now.saturating_duration_since(since) > UNSAID;
            let without = uncoded.then_some(Without::Coder);
            let without = gone.map(Without::Camera).or(without);
            if without.is_some() {
                self.want(talk, false);
                self.without = without;
            }
        }
        if let Some(state) = state {
            self.look(now, talk, &state);
        }
        let (goes, took) = {
            let kept = lock(&self.kept);
            (kept.meter.flow(now), kept.busy)
        };
        Shown {
            on: self.running.is_some(),
            without: self.without,
            rests,
            goes,
            comes: self.comes.flow(now),
            took,
        }
    }

    /// Looks after what the other side shows.
    fn look(&mut self, now: Instant, talk: &mut Talk, state: &State) {
        let broken = {
            let stand = lock(&self.glass.stand);
            self.awaits &= stand.scene.is_none();
            stand.scene.as_ref().is_some_and(Scene::broken)
        };
        if broken || !state.theirs.film {
            self.leave();
        }
        let mut stand = lock(&self.glass.stand);
        let Some(scene) = &stand.scene else {
            let start = state.theirs.film && stand.room.0 > 0;
            if start && !self.awaits && self.starts < STARTS {
                self.starts += 1;
                self.awaits = true;
                stand.told = stand.room;
                start_scene(&self.glass, stand.turn, stand.room, self.cinema.place);
            }
            // They need not send what nobody can read yet.
            return talk.watch(Sight::default());
        };
        scene.least(Duration::from_millis(state.voice.waiting.into()));
        ask(now, talk, scene);
        let long = stand.room.0.max(stand.room.1).div_ceil(16);
        talk.watch(Sight {
            side: u8::try_from(long).unwrap_or(u8::MAX),
            pace: scene.pace(),
            late: u8::try_from(scene.late(now).as_millis() / 4).unwrap_or(u8::MAX),
            seen: scene.seen(),
        });
    }
}

impl Drop for Films {
    fn drop(&mut self) {
        self.stop();
        self.leave();
    }
}

/// Asks the other side for what is missing here.
fn ask(now: Instant, talk: &mut Talk, scene: &Scene) {
    let trip = talk.state().and_then(|state| state.health.trip);
    if scene.asks(now, trip.unwrap_or(Duration::from_millis(100))) {
        talk.ask_fresh();
    }
}

/// Starts the process on a thread of its own: a system may take its time.
fn start_scene(glass: &Arc<Glass>, turn: u32, room: (u32, u32), place: Place) {
    let glass = glass.clone();
    let start = move || {
        let scene = Scene::start(room, place);
        let mut stand = lock(&glass.stand);
        if stand.turn == turn {
            if let Some(scene) = scene.as_ref().filter(|_| stand.told != room) {
                scene.room(stand.told);
            }
            stand.scene = scene;
        }
    };
    let _ = std::thread::Builder::new()
        .name("call screen".into())
        .spawn(start);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_of_pictures_is_counted_and_forgotten_when_none_come() {
        let (begin, mut meter) = (Instant::now(), Meter::default());
        let at = |ms: u64| begin + Duration::from_millis(ms);
        for n in 0..40 {
            meter.add(at(n * 33), 5_000, (1280, 720));
        }
        let flow = meter.flow(at(1_300)).unwrap();
        assert_eq!(flow.size, (1280, 720));
        assert!((flow.rate - 30.3).abs() < 1.5, "{flow:?}");
        assert!((1_150_000..1_300_000).contains(&flow.bits), "{flow:?}");
        assert_eq!(meter.flow(at(4_000)), None);
        // And what comes after a rest does not count with what was before it.
        meter.add(at(9_000), 5_000, (640, 360));
        assert_eq!(meter.flow(at(9_001)), None);
    }

    #[test]
    fn a_window_that_hardly_changes_tells_nobody() {
        let glass = Glass::default();
        let told = || lock(&glass.stand).told;
        glass.room((1000, 560));
        assert_eq!(told(), (1000, 560));
        for room in [(1040, 590), (700, 400), (0, 0)] {
            glass.room(room);
            assert_eq!(told(), (1000, 560), "{room:?}");
            assert_eq!(lock(&glass.stand).room, room);
        }
        for room in [(1100, 620), (600, 340)] {
            glass.room(room);
            assert_eq!(told(), room);
        }
    }
}
