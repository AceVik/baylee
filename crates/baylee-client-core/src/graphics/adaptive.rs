//! Device-local pressure measurement for the automatic graphics setting.
//! Timers for waiting players, replays and animation speed never feed this.

use super::Pace;

/// One independent sampler per scene. A busy table must not lower the
/// picture quality on the next visit to the lobby, or vice versa.
///
/// It gives relief in steps, one after each sustained miss, and takes them
/// back one by one. Whether a machine has room for the dearer step shows only
/// once it is taken, for a frame rate held at the display's says nothing of
/// the time left over: a step that had to be given again at once is therefore
/// taken back later and later, or the picture would change every few seconds.
#[derive(Debug)]
pub struct LoadWindow {
    seconds: f32,
    frames: u32,
    /// The most steps there are.
    steps: u8,
    /// The steps given now.
    level: u8,
    good_seconds: f32,
    /// Seconds without a miss before a step is first taken back.
    calm: f32,
    /// And before the next one is.
    patience: f32,
    /// Seconds a step has been back; `None` once that proved right.
    tried: Option<f32>,
    /// Frames longer than [`STALL`], one after another.
    long: u8,
    /// Seconds of the scene's arrival still to be passed over.
    arriving: f32,
    /// A step has to earn its place.
    proving: bool,
    /// Frames a second before the step just given, if it still has to.
    before: Option<f32>,
    /// Seconds without another step, after one that did not help.
    deaf: f32,
}

impl Default for LoadWindow {
    /// One step, taken back after a few clean windows.
    fn default() -> Self {
        Self::with_steps(1, 12.)
    }
}

/// The longest patience, however often a step had to be given again.
const PATIENCE_MOST: f32 = 300.0;

/// Longer than this is a stall, unless the next frames are as long.
const STALL: f32 = 0.25;

/// Longer than this and the app was suspended.
const ASLEEP: f32 = 2.0;

/// What a step has to do to the frame rate to have helped.
const HELPED: f32 = 1.1;

/// How long a scene is still loading once it is there. A long frame counts
/// for no more than [`STALL`], or three of them would be the whole of it.
const ARRIVAL: f32 = 4.0;

/// Fewer frames than this are a stall, however long they took.
const FEWEST: u32 = 8;

impl LoadWindow {
    /// A sampler that gives relief in as many steps, and takes one back after
    /// so many seconds without a miss.
    #[must_use]
    pub const fn with_steps(steps: u8, calm: f32) -> Self {
        Self {
            seconds: 0.,
            frames: 0,
            steps,
            level: 0,
            good_seconds: 0.,
            calm,
            patience: calm,
            tried: None,
            long: 0,
            arriving: 0.,
            proving: false,
            before: None,
            deaf: 0.,
        }
    }

    /// The same, but a step that does not make the frames faster is taken back
    /// at once, and none given for five minutes: the graphics chip was not
    /// what held them up. Not for a phone, which slows down while it is
    /// relieved, because it grows warm.
    #[must_use]
    pub const fn proving(self) -> Self {
        Self {
            proving: true,
            ..self
        }
    }

    /// The same, with so many steps given from the start: for a machine that
    /// is slow until it proves otherwise.
    #[must_use]
    pub const fn relieved(self, level: u8) -> Self {
        Self { level, ..self }
    }

    /// A scene begins or changes: its first seconds load what it shows, and
    /// say nothing of what it costs to draw.
    pub fn arrive(&mut self) {
        self.seconds = 0.;
        self.frames = 0;
        self.long = 0;
        self.arriving = ARRIVAL;
    }

    /// Suspended apps, 30 Hz film playback and loading stalls are not samples
    /// of the cost of interactive rendering. Probe only while targeting 60+.
    /// One long frame is a stall and is passed over; the third in a row is how
    /// this machine draws, and the slowest machines need the relief most.
    pub fn observe(&mut self, dt: f32, pace: Pace, interactive: bool) {
        let resting = matches!(pace, Pace::Paused | Pace::Fps(0..=59));
        if !interactive || resting || !(0.000_1..=ASLEEP).contains(&dt) {
            self.seconds = 0.;
            self.frames = 0;
            self.long = 0;
            // A phone's table rests between two touches: what held before the
            // rest goes on counting after it.
            if !resting {
                self.good_seconds = 0.;
            }
            return;
        }
        if self.arriving > 0. {
            self.arriving -= dt.min(STALL);
            return;
        }
        if dt > STALL {
            self.long = self.long.saturating_add(1);
        } else {
            if (3..FEWEST).contains(&u32::from(self.long)) {
                // Over after a few: a stall after all, and not to be counted.
                self.seconds = 0.;
                self.frames = 0;
            }
            self.long = 0;
        }
        if (1..3).contains(&self.long) {
            return;
        }
        self.seconds += dt;
        self.frames += 1;
        if self.seconds < 2.5 || self.frames < FEWEST {
            return;
        }
        // 2.5 s at 10 kHz is still exact in f32.
        #[allow(clippy::cast_precision_loss)]
        let fps = self.frames as f32 / self.seconds;
        self.deaf -= self.seconds;
        if self
            .before
            .take()
            .is_some_and(|before| fps < before * HELPED)
        {
            self.level -= 1;
            self.tried = None;
            self.good_seconds = 0.;
            self.deaf = PATIENCE_MOST;
        } else if fps < 43. {
            self.miss(fps);
        } else {
            self.hold(fps >= 56.);
        }
        self.seconds = 0.;
        self.frames = 0;
    }

    /// A window below the aim: one step more.
    fn miss(&mut self, fps: f32) {
        self.good_seconds = 0.;
        if self.level == self.steps || self.deaf > 0. {
            return;
        }
        self.level += 1;
        self.before = self.proving.then_some(fps);
        self.patience = match self.tried.take() {
            Some(_) => (self.patience * 2.).min(PATIENCE_MOST),
            None => self.calm,
        };
    }

    /// A window that held; `clean` says that it reached the display's rate.
    fn hold(&mut self, clean: bool) {
        if let Some(held) = &mut self.tried {
            *held += self.seconds;
            if *held >= PATIENCE_MOST {
                self.tried = None;
            }
        }
        if !clean || self.level == 0 {
            self.good_seconds = 0.;
            return;
        }
        self.good_seconds += self.seconds;
        if self.good_seconds >= self.patience {
            self.level -= 1;
            self.good_seconds = 0.;
            self.tried = Some(0.);
        }
    }

    /// The steps of relief in force. More only after a sustained miss, fewer
    /// only after several clean windows.
    #[must_use]
    pub const fn level(&self) -> u8 {
        self.level
    }

    /// Whether there is any.
    #[must_use]
    pub const fn constrained(&self) -> bool {
        self.level > 0
    }
}

/// Whether a film keeps up with its clock. What a browser says of its own
/// decoder is not always so, and a decoder too slow for a film shows it.
#[derive(Debug, Default)]
pub struct FilmWindow {
    seconds: f32,
    late: f32,
}

/// A picture this old is late: a decoder fast enough for the film has caught
/// up with any stall of the page long before.
const LATE: f32 = 0.25;

impl FilmWindow {
    /// One look at the film, `dt` seconds after the last, with its newest
    /// picture `behind` seconds old. True when the pictures were late for most
    /// of three seconds.
    pub fn observe(&mut self, dt: f32, behind: f32) -> bool {
        if dt > STALL {
            // The page stood still, which says nothing of the decoder.
            return false;
        }
        self.seconds += dt;
        if behind > LATE {
            self.late += dt;
        }
        if self.seconds < 3. {
            return false;
        }
        let late = self.late > self.seconds * 0.6;
        *self = Self::default();
        late
    }
}

/// Whether a film's decoder still answers. One that fell silent reports no
/// error: it takes packets, and no picture comes back.
#[derive(Debug, Default)]
pub struct FilmSilence {
    seconds: f32,
}

/// Longer than any decoder needs for its first picture on a busy machine.
const SILENT: f32 = 10.;

impl FilmSilence {
    /// One look at a decoder that has packets, `dt` seconds after the last:
    /// `waiting` says that no picture of it lies ready. True once that has
    /// been so for ten seconds of a page that ran.
    pub fn observe(&mut self, dt: f32, waiting: bool) -> bool {
        if !waiting {
            self.seconds = 0.;
        } else if dt <= STALL {
            self.seconds += dt;
        }
        self.seconds >= SILENT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three long frames while a scene loaded took the edge smoothing away
    /// for twelve seconds.
    #[test]
    fn what_a_scene_loads_is_not_what_it_costs() {
        let mut sample = LoadWindow::default();
        for _ in 0..3 {
            sample.observe(0.9, Pace::Fps(60), true);
        }
        for _ in 0..300 {
            sample.observe(1. / 60., Pace::Fps(60), true);
        }
        assert!(!sample.constrained(), "three frames are a stall");
        sample.arrive();
        for _ in 0..12 {
            sample.observe(0.3, Pace::Fps(60), true);
        }
        for _ in 0..300 {
            sample.observe(1. / 60., Pace::Fps(60), true);
        }
        assert!(!sample.constrained(), "nor are a scene's first seconds");
        sample.arrive();
        for _ in 0..60 {
            sample.observe(0.3, Pace::Fps(60), true);
        }
        assert!(sample.constrained(), "a slow machine stays slow");
    }

    #[test]
    fn a_film_is_late_when_its_decoder_is_and_not_when_the_page_was() {
        let frame = 1. / 60.;
        let mut slow = FilmWindow::default();
        // Half the film's speed: half a second more behind with each second.
        #[allow(clippy::cast_precision_loss)]
        let late = (0..360).any(|n| slow.observe(frame, n as f32 * frame / 2.));
        assert!(late);
        let mut quick = FilmWindow::default();
        for n in 0..3600_u16 {
            // A page that stood still every five seconds, and caught up.
            let dt = if n % 300 == 0 { 1.2 } else { frame };
            let behind = if n % 300 < 30 { 0.6 } else { 0.02 };
            assert!(!quick.observe(dt, behind), "at {n}");
        }
    }

    #[test]
    fn a_decoder_is_silent_after_ten_seconds_without_a_picture() {
        let frame = 1. / 60.;
        let mut dead = FilmSilence::default();
        let given_up = (0..1200).position(|_| dead.observe(frame, true));
        assert!(given_up.is_some_and(|n| (590..=610).contains(&n)));
        let mut slow = FilmSilence::default();
        for n in 1..6000 {
            assert!(!slow.observe(frame, n % 300 != 0), "a picture now and then");
        }
        let mut hidden = FilmSilence::default();
        assert!(!hidden.observe(60., true), "a page put aside asked nothing");
    }

    #[test]
    fn film_pacing_and_backgrounding_do_not_teach_a_false_gpu_limit() {
        let mut sample = LoadWindow::default();
        for _ in 0..500 {
            sample.observe(1. / 30., Pace::Fps(30), true);
            sample.observe(1. / 20., Pace::Fps(60), false);
        }
        sample.observe(8., Pace::Fps(60), true);
        assert!(!sample.constrained());
    }

    /// A desktop whose processor is busy would get a coarser picture and not
    /// one frame more.
    #[test]
    fn a_step_that_does_not_help_is_taken_back_and_not_tried_at_once() {
        let frames = |sample: &mut LoadWindow, rate: u16, seconds: u16| {
            for _ in 0..rate * seconds {
                sample.observe(1. / f32::from(rate), Pace::Unlimited, true);
            }
        };
        let mut sample = LoadWindow::with_steps(2, 60.).proving();
        frames(&mut sample, 30, 3);
        assert_eq!(sample.level(), 1, "tried once");
        frames(&mut sample, 31, 3);
        assert_eq!(sample.level(), 0, "no faster for it");
        frames(&mut sample, 30, 280);
        assert_eq!(sample.level(), 0, "and left alone");
        let again = (0..25).any(|_| {
            frames(&mut sample, 30, 1);
            sample.level() == 1
        });
        assert!(again, "until that may have changed");

        // One that helped stays, and the next has to help too.
        let mut sample = LoadWindow::with_steps(2, 60.).proving();
        frames(&mut sample, 20, 3);
        frames(&mut sample, 28, 3);
        assert_eq!(sample.level(), 2);
        frames(&mut sample, 28, 30);
        assert_eq!(sample.level(), 1);
    }

    /// A phone starts small and grows only once it had time to spare.
    #[test]
    fn a_relieved_machine_gives_its_steps_back_one_by_one() {
        let mut sample = LoadWindow::with_steps(2, 60.).relieved(2);
        assert_eq!(sample.level(), 2);
        let frames = |sample: &mut LoadWindow, seconds: u16| {
            for _ in 0..seconds * 60 {
                sample.observe(1. / 60., Pace::Fps(60), true);
            }
            sample.level()
        };
        assert_eq!(frames(&mut sample, 50), 2, "not at once");
        assert_eq!(frames(&mut sample, 15), 1);
        assert_eq!(frames(&mut sample, 65), 0);
    }

    /// A table at three or four pictures a second kept its dearest setting for
    /// good: every one of its frames was taken for a stall.
    #[test]
    fn the_slowest_machine_is_seen_and_a_lone_stall_is_not() {
        let mut slow = LoadWindow::default();
        for _ in 0..14 {
            slow.observe(0.3, Pace::Fps(60), true);
        }
        assert!(slow.constrained());
        let mut uneven = LoadWindow::default();
        for frame in 0..30 {
            uneven.observe(if frame % 2 == 0 { 0.2 } else { 0.3 }, Pace::Fps(60), true);
        }
        assert!(uneven.constrained());
        let mut quick = LoadWindow::default();
        for frame in 0..900 {
            let dt = if frame % 60 < 2 { 0.6 } else { 1. / 60. };
            quick.observe(dt, Pace::Fps(60), true);
        }
        assert!(!quick.constrained());
    }

    /// Seconds of one frame rate.
    fn at(sample: &mut LoadWindow, fps: f32, seconds: f32) {
        let mut left = seconds;
        while left > 0. {
            sample.observe(1. / fps, Pace::Fps(60), true);
            left -= 1. / fps;
        }
    }

    #[test]
    fn relief_comes_in_steps_and_goes_in_steps() {
        let mut sample = LoadWindow::with_steps(2, 12.);
        at(&mut sample, 25., 3.);
        assert_eq!(sample.level(), 1);
        at(&mut sample, 60., 5.);
        assert_eq!(sample.level(), 1, "the first step was enough");
        at(&mut sample, 25., 6.);
        assert_eq!(sample.level(), 2);
        at(&mut sample, 25., 30.);
        assert_eq!(sample.level(), 2, "there are no more");
        at(&mut sample, 50., 60.);
        assert_eq!(sample.level(), 2, "held, and nothing to spare");
        at(&mut sample, 60., 14.);
        assert_eq!(sample.level(), 1);
        at(&mut sample, 60., 14.);
        assert_eq!(sample.level(), 0);
    }

    /// A phone's table slows down a few seconds after each touch.
    #[test]
    fn a_rest_between_two_touches_does_not_start_the_wait_anew() {
        let mut sample = LoadWindow::with_steps(1, 12.);
        at(&mut sample, 25., 3.);
        assert_eq!(sample.level(), 1);
        for _ in 0..6 {
            at(&mut sample, 60., 3.);
            for _ in 0..60 {
                sample.observe(1. / 30., Pace::Fps(30), true);
            }
        }
        assert_eq!(sample.level(), 0);
    }

    /// A machine that holds its rate with a step and not without it changes
    /// the picture ever more rarely, and not every quarter of a minute.
    #[test]
    fn a_step_taken_back_in_vain_is_left_alone_for_longer() {
        let mut sample = LoadWindow::with_steps(2, 12.);
        let mut changes = Vec::new();
        let (mut now, mut level) = (0., 0);
        while now < 1800. {
            let fps = if sample.level() == 0 { 30. } else { 60. };
            sample.observe(1. / fps, Pace::Fps(60), true);
            now += 1. / fps;
            if sample.level() != level {
                level = sample.level();
                assert!(level < 2);
                changes.push(now);
            }
        }
        // Down at once, then up and down again after 12, 24, 48 … seconds.
        assert!((12..=22).contains(&changes.len()), "{changes:?}");
        let pauses: Vec<f32> = changes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[given, back]| back - given)
            .collect();
        assert!(pauses.windows(2).all(|p| p[1] >= p[0] - 3.), "{pauses:?}");
        assert!(pauses[pauses.len() - 1] > 250., "{pauses:?}");
    }

    /// A board that grew heavy long after a step came back is a new miss.
    #[test]
    fn what_held_for_minutes_was_right() {
        let mut sample = LoadWindow::with_steps(1, 12.);
        at(&mut sample, 30., 3.);
        at(&mut sample, 60., 16.);
        assert_eq!(sample.level(), 0);
        at(&mut sample, 60., 320.);
        at(&mut sample, 30., 6.);
        assert_eq!(sample.level(), 1);
        at(&mut sample, 60., 16.);
        assert_eq!(sample.level(), 0, "after the first pause again");
    }

    #[test]
    fn recovery_needs_headroom_and_no_single_slow_frame_can_flip_the_preset() {
        let mut sample = LoadWindow::default();
        sample.observe(0.2, Pace::Fps(60), true);
        for _ in 0..160 {
            sample.observe(1. / 60., Pace::Fps(60), true);
        }
        assert!(!sample.constrained());
        for _ in 0..150 {
            sample.observe(1. / 30., Pace::Fps(60), true);
        }
        assert!(sample.constrained());
        for _ in 0..250 {
            sample.observe(1. / 60., Pace::Fps(60), true);
        }
        assert!(sample.constrained());
        for _ in 0..800 {
            sample.observe(1. / 60., Pace::Fps(60), true);
        }
        assert!(!sample.constrained());
    }
}
