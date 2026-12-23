//! How the home moves: every change runs from where the last one had got to.

/// The shape of a movement.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Curve {
    /// Quick at first, and slow into its end.
    Out,
    /// Slow at first: something heavy that is set off.
    In,
}

/// A number on its way to another.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tween {
    from: f32,
    to: f32,
    seconds: f32,
    gone: f32,
    curve: Curve,
}

impl Tween {
    /// A number at rest.
    #[must_use]
    pub const fn at(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            seconds: 0.0,
            gone: 0.0,
            curve: Curve::Out,
        }
    }

    /// Where it is now.
    #[must_use]
    pub fn now(&self) -> f32 {
        if self.done() {
            return self.to;
        }
        let t = (self.gone / self.seconds).clamp(0.0, 1.0);
        let along = match self.curve {
            Curve::Out => 1.0 - (1.0 - t).powi(3),
            Curve::In => t.powi(3),
        };
        self.from + (self.to - self.from) * along
    }

    /// Where it is going.
    #[must_use]
    pub const fn goal(&self) -> f32 {
        self.to
    }

    /// Whether it has arrived.
    #[must_use]
    pub fn done(&self) -> bool {
        self.gone >= self.seconds
    }

    /// Sends it to `to` from where it is now, over this many seconds; at
    /// once with none. Sent where it already goes, it goes on as it was.
    pub fn send(&mut self, to: f32, seconds: f32, curve: Curve) {
        if self.to.to_bits() == to.to_bits() && (seconds > 0.0 || self.done()) {
            return;
        }
        *self = Self {
            from: self.now(),
            to,
            seconds: seconds.max(0.0),
            gone: 0.0,
            curve,
        };
    }

    /// Lets time pass. Returns whether it moved.
    pub fn pass(&mut self, seconds: f32) -> bool {
        if self.done() {
            return false;
        }
        self.gone += seconds.max(0.0);
        true
    }
}

/// The lantern's flame at a moment, 0 to 1: two waves that never fall
/// together. The table's light reads the same waves (`scene.wesl`).
#[must_use]
pub fn flicker(seconds: f32) -> f32 {
    use std::f32::consts::TAU;
    let slow = (TAU * 3.1 * seconds).sin();
    let quick = (TAU * 7.3 * seconds + 1.3).sin();
    (0.6 * slow + 0.4 * quick).clamp(0.0, 1.0)
}
