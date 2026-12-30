//! A controller's state, frame by frame, turned into presses, steps and holds.
//!
//! One [`Reader`] for each controller. It is told what is held and where the
//! sticks stand ([`Snapshot`]) and answers with what that means ([`Heard`]).

use super::{PadButton, Skipped, Way};

/// A set of buttons.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Buttons(u16);

impl Buttons {
    /// The same with `button` in it.
    #[must_use]
    pub const fn with(self, button: PadButton) -> Self {
        Self(self.0 | 1 << button as u16)
    }

    /// Whether `button` is in it.
    #[must_use]
    pub const fn has(self, button: PadButton) -> bool {
        self.0 & 1 << button as u16 != 0
    }

    /// Whether nothing is.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The buttons of this set that are not in `other`.
    #[must_use]
    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// The buttons of both.
    #[must_use]
    pub const fn and(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Each button in it.
    pub fn iter(self) -> impl Iterator<Item = PadButton> {
        PadButton::ALL
            .into_iter()
            .filter(move |button| self.has(*button))
    }
}

/// What a controller says in one frame. A stick's axes run from −1 to 1, right
/// and up.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Snapshot {
    /// The buttons that are down.
    pub held: Buttons,
    /// The left stick.
    pub left: (f32, f32),
    /// The right stick.
    pub right: (f32, f32),
}

/// A stick counts as pushed from here on, and until it is back under
/// [`LET_GO`], so that a thumb at the edge does not stutter.
pub const PUSHED: f32 = 0.5;
/// See [`PUSHED`].
pub const LET_GO: f32 = 0.35;
/// How much further the other axis must be pushed before a held direction
/// turns: a thumb is never quite straight.
const TURNS: f32 = 1.35;
/// How long a direction is held before it repeats, in seconds.
pub const REPEATS_AFTER: f64 = 0.40;
/// And how often it then does.
pub const REPEATS_EVERY: f64 = 0.11;
/// How long the skip is held for the next phase, in seconds.
pub const SKIPS_PHASE: f64 = 0.6;
/// And for the next turn.
pub const SKIPS_TURN: f64 = 1.5;
/// How long a stick is held before it says whose hand the player has, in
/// seconds.
pub const LEANS: f64 = 0.2;

/// How long a stick has been away from the middle.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Lean {
    #[default]
    Rests,
    Since(f64),
    /// It was said, or the stick was out as the controller appeared: a worn or
    /// a wrongly read one, which has to be in the middle first.
    Said,
}

impl Lean {
    /// Takes one frame and says whether it is long enough now.
    fn step(&mut self, out: bool, now: f64) -> bool {
        let long = matches!(*self, Self::Since(since) if now - since >= LEANS);
        *self = match *self {
            _ if !out => Self::Rests,
            Self::Rests => Self::Since(now),
            _ if long => Self::Said,
            was => was,
        };
        out && long
    }
}

/// A direction that is held, and when it speaks again.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Repeat {
    way: Option<Way>,
    again: f64,
}

impl Repeat {
    fn step(&mut self, way: Option<Way>, now: f64) -> Option<Way> {
        if way != self.way {
            self.way = way;
            self.again = now + REPEATS_AFTER;
            return way;
        }
        let way = way?;
        if now < self.again {
            return None;
        }
        self.again = now + REPEATS_EVERY;
        Some(way)
    }
}

/// The direction a stick is pushed in, given the one it was.
#[must_use]
pub fn pushed((x, y): (f32, f32), was: Option<Way>) -> Option<Way> {
    let far = x.abs().max(y.abs());
    if far < if was.is_some() { LET_GO } else { PUSHED } {
        return None;
    }
    let across = matches!(was, Some(Way::Left | Way::Right));
    let level = if was.is_none() {
        x.abs() >= y.abs()
    } else if across {
        y.abs() < x.abs() * TURNS
    } else {
        x.abs() >= y.abs() * TURNS
    };
    Some(match (level, if level { x } else { y } > 0.0) {
        (true, true) => Way::Right,
        (true, false) => Way::Left,
        (false, true) => Way::Up,
        (false, false) => Way::Down,
    })
}

/// What a frame of a controller means.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Heard {
    /// The buttons that went down in this frame, the cross's excepted.
    pub pressed: Buttons,
    /// The buttons that are down.
    pub held: Buttons,
    /// A step of the left stick or the cross, once and then repeating.
    pub way: Option<Way>,
    /// Where the left stick or the cross points, for the menu round the stick:
    /// as far as it is pushed, right and up.
    pub tilt: (f32, f32),
    /// A step of the right stick.
    pub read: Option<Way>,
    /// The skip was let go of after the phase's time, or held for the turn's.
    pub skipped: Option<Skipped>,
    /// How far the ring of the skip is filled: 0 to 1 for the phase, 1 to 2 on
    /// to the turn. `None` while it is not held.
    pub filling: Option<f32>,
    /// Whether the controller was used: a button went down. A stick that moves
    /// is no sign of a hand, since a worn one moves by itself.
    pub used: bool,
    /// Whether it was used, or a stick has been held away from the middle for
    /// [`LEANS`], said once: one sample too far is noise, and this is a thumb.
    pub taken_up: bool,
}

/// One controller's memory.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Reader {
    /// The last frame's buttons. `None` before the first: what is held as a
    /// controller appears, or as the window comes to the front, is no press.
    was: Option<Buttons>,
    left: Option<Way>,
    right: Option<Way>,
    walks: Repeat,
    reads: Repeat,
    leans: Lean,
    /// Since when the skip is held.
    skip: Option<f64>,
    /// It was in hand before. Until then its sticks say nothing.
    known: bool,
}

impl Reader {
    /// Forgets what is held: nothing of it counts until it was let go.
    pub fn forget(&mut self) {
        *self = Self {
            known: self.known,
            ..Self::default()
        };
    }

    /// Whether a button is down or a stick held over. A worn stick's own
    /// drift stays below that, and before a first press none counts.
    #[must_use]
    pub fn in_hand(&self) -> bool {
        let stick = self.left.is_some() || self.right.is_some();
        self.known && (stick || self.was.is_some_and(|held| !held.is_empty()))
    }

    /// Lets go of the skip, which counts again once it was pressed anew: what
    /// it was held for is over.
    pub fn drop_the_skip(&mut self) {
        self.skip = None;
    }

    /// Takes one frame at `now`, in seconds.
    pub fn step(&mut self, pad: Snapshot, now: f64) -> Heard {
        let Some(was) = self.was else {
            self.was = Some(pad.held);
            self.left = pushed(pad.left, None);
            self.right = pushed(pad.right, None);
            self.walks = Repeat {
                way: cross(pad.held).or(self.left),
                again: f64::INFINITY,
            };
            self.reads = Repeat {
                way: self.right,
                again: f64::INFINITY,
            };
            self.leans = Lean::Said;
            return Heard {
                held: pad.held,
                ..Heard::default()
            };
        };
        self.was = Some(pad.held);
        let new = pad.held.without(was);
        let (left, right) = (pushed(pad.left, self.left), pushed(pad.right, self.right));
        (self.left, self.right) = (left, right);
        let leans = self.leans.step(left.is_some() || right.is_some(), now);
        let taken_up = !new.is_empty() || leans;
        self.known |= taken_up;
        let (skipped, filling) = self.skips(pad.held, new, now);
        Heard {
            pressed: PadButton::ALL
                .into_iter()
                .filter(|button| button.way().is_none() && new.has(*button))
                .fold(Buttons::default(), Buttons::with),
            held: pad.held,
            way: self
                .walks
                .step(cross(pad.held).or(left), now)
                .filter(|_| self.known),
            tilt: if self.known {
                leaning(pad.held).unwrap_or(pad.left)
            } else {
                (0.0, 0.0)
            },
            read: self.reads.step(right, now).filter(|_| self.known),
            skipped,
            filling,
            used: !new.is_empty(),
            taken_up,
        }
    }

    fn skips(&mut self, held: Buttons, new: Buttons, now: f64) -> (Option<Skipped>, Option<f32>) {
        const SKIP: PadButton = PadButton::TriggerRight;
        if new.has(SKIP) {
            self.skip = Some(now);
        }
        let Some(since) = self.skip else {
            return (None, None);
        };
        let for_ = now - since;
        if !held.has(SKIP) {
            self.skip = None;
            return ((for_ >= SKIPS_PHASE).then_some(Skipped::Phase), None);
        }
        if for_ >= SKIPS_TURN {
            self.skip = None;
            return (Some(Skipped::Turn), None);
        }
        #[allow(clippy::cast_possible_truncation)] // a share of a second and a half
        let filled = if for_ < SKIPS_PHASE {
            for_ / SKIPS_PHASE
        } else {
            1.0 + ((for_ - SKIPS_PHASE) / (SKIPS_TURN - SKIPS_PHASE)).min(1.0)
        } as f32;
        (None, Some(filled))
    }
}

/// The direction the cross is held in.
fn cross(held: Buttons) -> Option<Way> {
    held.iter().find_map(PadButton::way)
}

/// Where the cross points, two of its arms together aslant.
fn leaning(held: Buttons) -> Option<(f32, f32)> {
    let arm = |button| f32::from(u8::from(held.has(button)));
    let x = arm(PadButton::Right) - arm(PadButton::Left);
    let y = arm(PadButton::Up) - arm(PadButton::Down);
    (x != 0.0 || y != 0.0).then_some((x, y))
}

#[cfg(test)]
mod tests;
