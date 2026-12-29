//! How one sky becomes another when it is told to.
//!
//! The clock moves the sun by itself, too slowly to be seen. A change of
//! setting, or a card that makes it night, moves it all at once, and then the
//! sky does not dissolve from one picture into the other: the sun goes down,
//! through the gold and the blue hour, in a few seconds.

use super::SkyPhase;

/// Less than this is the clock ticking, not a change: it is followed as it
/// is, without a passage.
const TICK: f32 = 0.02;
/// The smallest step of the clock that is worth drawing again: a quarter of
/// a minute at dusk, and less than one step of a byte in every colour.
const STEP: f32 = 1.0 / 1024.0;
/// How far from the horizon a passage takes its time, and by how much it
/// hurries beyond: the change is in the twilight, not at noon.
const SLOW: f32 = 0.42;
const HURRY: f32 = 0.25;

/// The sky on its way from one phase to another.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Passage {
    from: SkyPhase,
    to: SkyPhase,
    shown: SkyPhase,
    /// 0 at the start, 1 on arrival.
    done: f32,
}

impl Passage {
    /// A sky that stands where it is.
    #[must_use]
    pub const fn at(phase: SkyPhase) -> Self {
        Self {
            from: phase,
            to: phase,
            shown: phase,
            done: 1.0,
        }
    }

    /// The sky on screen now.
    #[must_use]
    pub const fn shown(&self) -> SkyPhase {
        self.shown
    }

    /// Goes on towards `want` for `dt` seconds of a passage that takes
    /// `seconds` in all; none at all is there at once. True when the sky on
    /// screen is another one now.
    pub fn toward(&mut self, want: SkyPhase, seconds: f32, dt: f32) -> bool {
        let before = self.shown;
        let moved = (want.sun - self.to.sun).abs();
        let other = (want.glow - self.to.glow).abs() > 0.25;
        if seconds <= 0.0 {
            *self = Self::at(want);
        } else if moved > TICK || other {
            *self = Self {
                from: self.shown,
                to: want,
                shown: self.shown,
                done: 0.0,
            };
        } else if self.done < 1.0 {
            self.to = want;
        } else if moved >= STEP {
            *self = Self::at(want);
        }
        if self.done < 1.0 {
            self.done = (self.done + dt / seconds).min(1.0);
            self.shown = self.part_way();
        }
        self.shown != before
    }

    fn part_way(&self) -> SkyPhase {
        if self.done >= 1.0 {
            return self.to;
        }
        let t = self.done * self.done * (3.0 - 2.0 * self.done);
        let (from, to) = (slowed(self.from.sun), slowed(self.to.sun));
        // A sky that gets darker goes through an evening, whatever the clock
        // says, and one that gets lighter through a morning. High up and far
        // down there is no telling the two apart, which is where it turns.
        let through = if to < from { 1.0 } else { -1.0 };
        let turn = |side: f32, sun: f32, t: f32| {
            if sun.abs() > SLOW {
                through
            } else {
                side + (through - side) * t
            }
        };
        let side = if t < 0.5 {
            turn(self.from.side, self.from.sun, t * 2.0)
        } else {
            turn(self.to.side, self.to.sun, (1.0 - t) * 2.0)
        };
        let natural = SkyPhase::at(hurried(from + (to - from) * t), side);
        SkyPhase {
            glow: natural
                .glow
                .max(self.from.glow + (self.to.glow - self.from.glow) * t),
            ..natural
        }
    }
}

/// The sun's height with the hours outside the twilight squeezed.
fn slowed(sun: f32) -> f32 {
    let far = (sun.abs() - SLOW).max(0.0);
    (sun.abs().min(SLOW) + far * HURRY).copysign(sun)
}

/// And back.
fn hurried(slow: f32) -> f32 {
    let far = (slow.abs() - SLOW).max(0.0);
    (slow.abs().min(SLOW) + far / HURRY).copysign(slow)
}
