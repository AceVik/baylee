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

/// A number on a spring. It is never set off anew: it has a place and a
/// speed, and a goal that may change at any moment, so nothing it moves can
/// jump, in place or in speed.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Spring {
    at: f32,
    speed: f32,
    to: f32,
}

/// How a spring pulls.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pull {
    /// How fast it would swing by itself, in radians a second.
    pub rate: f32,
    /// How much it is held back: 1 comes to rest without passing its goal,
    /// less swings past it.
    pub held: f32,
}

impl Pull {
    /// A pull of this rate, held back this much.
    #[must_use]
    pub const fn of(rate: f32, held: f32) -> Self {
        Self { rate, held }
    }
}

/// How near its goal, and how slow, a spring is at rest: a thousandth of the
/// way moves nothing by a pixel.
const REST: f32 = 0.001;

impl Spring {
    /// A number at rest.
    #[must_use]
    pub const fn at(value: f32) -> Self {
        Self {
            at: value,
            speed: 0.0,
            to: value,
        }
    }

    /// Where it is now.
    #[must_use]
    pub const fn now(&self) -> f32 {
        self.at
    }

    /// Where it is pulled to.
    #[must_use]
    pub const fn goal(&self) -> f32 {
        self.to
    }

    /// Whether it has come to rest on its goal.
    #[must_use]
    pub fn done(&self) -> bool {
        self.speed.to_bits() << 1 == 0 && self.at.to_bits() == self.to.to_bits()
    }

    /// Sends it on from where it is, as fast as it is.
    pub const fn send(&mut self, to: f32) {
        self.to = to;
    }

    /// Puts it on its goal, at rest.
    pub const fn arrive(&mut self) {
        self.at = self.to;
        self.speed = 0.0;
    }

    /// Lets time pass, by the spring's own equation and not by small steps:
    /// one frame of a thirtieth of a second ends where two of a sixtieth do.
    pub fn pass(&mut self, seconds: f32, pull: Pull) {
        if self.done() || seconds <= 0.0 {
            return;
        }
        let (rate, held) = (pull.rate, pull.held.clamp(0.0, 1.0));
        let (off, speed) = (self.at - self.to, self.speed);
        let gone = (-held * rate * seconds).exp();
        let swing = rate * (1.0 - held * held).sqrt();
        let (off, speed) = if swing > 1e-3 {
            let (sin, cos) = (swing * seconds).sin_cos();
            (
                off * cos + (speed + held * rate * off) / swing * sin,
                speed * cos - (rate * rate * off + held * rate * speed) / swing * sin,
            )
        } else {
            let along = speed + rate * off;
            (off + along * seconds, speed - rate * along * seconds)
        };
        self.at = self.to + off * gone;
        self.speed = speed * gone;
        if (self.at - self.to).abs() < REST && self.speed.abs() < REST * rate {
            self.arrive();
        }
    }
}

/// Moves a number towards another in a straight line, `seconds` for the way
/// from 0 to 1; at once with none.
pub(super) fn fade(at: &mut f32, to: f32, passed: f32, seconds: f32) {
    let most = if seconds > 0.0 { passed / seconds } else { 1.0 };
    *at += (to - *at).clamp(-most, most);
}
