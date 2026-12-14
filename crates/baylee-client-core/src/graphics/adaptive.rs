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
}

impl LoadWindow {
    /// Suspended apps, 30 Hz film playback and loading stalls are not samples
    /// of the cost of interactive rendering. Probe only while targeting 60+.
    pub fn observe(&mut self, dt: f32, pace: Pace, interactive: bool) {
        if !interactive
            || matches!(pace, Pace::Paused | Pace::Fps(0..=59))
            || !(0.000_1..=0.25).contains(&dt)
        {
            self.seconds = 0.;
            self.frames = 0;
            self.good_seconds = 0.;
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
