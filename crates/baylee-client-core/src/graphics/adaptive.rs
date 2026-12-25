//! Device-local pressure measurement for the automatic graphics setting.
//! Timers for waiting players, replays and animation speed never feed this.

use super::Pace;

/// One independent sampler per scene. A busy table must not lower the
/// picture quality on the next visit to the lobby, or vice versa.
#[derive(Debug, Default)]
pub struct LoadWindow {
    seconds: f32,
    frames: u32,
    relief: bool,
    good_seconds: f32,
    /// Frames longer than [`STALL`], one after another.
    long: u8,
    /// Seconds of the scene's arrival still to be passed over.
    arriving: f32,
}

/// Longer than this is a stall, unless the next frames are as long.
const STALL: f32 = 0.25;

/// Longer than this and the app was suspended.
const ASLEEP: f32 = 2.0;

/// How long a scene is still loading once it is there. A long frame counts
/// for no more than [`STALL`], or three of them would be the whole of it.
const ARRIVAL: f32 = 4.0;

/// Fewer frames than this are a stall, however long they took.
const FEWEST: u32 = 8;

impl LoadWindow {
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
        if !interactive
            || matches!(pace, Pace::Paused | Pace::Fps(0..=59))
            || !(0.000_1..=ASLEEP).contains(&dt)
        {
            self.seconds = 0.;
            self.frames = 0;
            self.good_seconds = 0.;
            self.long = 0;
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
        if fps < 43. {
            self.relief = true;
        }
        if self.relief && fps >= 56. {
            self.good_seconds += self.seconds;
            if self.good_seconds >= 12. {
                self.relief = false;
                self.good_seconds = 0.;
            }
        } else {
            self.good_seconds = 0.;
        }
        self.seconds = 0.;
        self.frames = 0;
    }

    /// True only after a sustained miss. Recovery needs several clean windows.
    #[must_use]
    pub const fn constrained(&self) -> bool {
        self.relief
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
