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
}

/// Longer than this is a stall, unless the next frames are as long.
const STALL: f32 = 0.25;

/// Longer than this and the app was suspended.
const ASLEEP: f32 = 2.0;

impl LoadWindow {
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
        self.long = if dt > STALL {
            self.long.saturating_add(1)
        } else {
            0
        };
        if (1..3).contains(&self.long) {
            return;
        }
        self.seconds += dt;
        self.frames += 1;
        if self.seconds < 2.5 {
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

#[cfg(test)]
mod tests {
    use super::*;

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
