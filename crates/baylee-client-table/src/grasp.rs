//! What it takes to carry something with a mouse or a finger: when a press
//! becomes a carry and when a scroll, where the pointer is and whether it
//! still holds, how a list goes on under it at its edge, and how the others
//! make room.
//!
//! The trigger sheet, zone dialog and lobby use the same rules. What is carried
//! and what letting go of it means is theirs.

use bevy::picking::pointer::{PointerId, PointerLocation};
use bevy::prelude::*;
use std::time::Duration;

/// How far a mouse, or a finger on a grip, goes before a press is a carry.
const SLOP: f32 = 6.0;
/// A card lifts before the longer hold that opens a reader.
pub const HOLD: Duration = Duration::from_millis(180);
/// How near the list's edge something carried scrolls it.
const EDGE: f32 = 40.0;
/// How fast, in pixels a second.
const SCROLL: f32 = 520.0;
/// The rate at which what makes room glides: there in about 140 ms.
pub(crate) const GLIDE: f32 = 21.0;

/// A pointer that went down on something, until it is let go of.
#[derive(Clone, Copy, Debug)]
pub struct Press {
    /// The pointer that went down.
    pub pointer: PointerId,
    /// Where it went down.
    pub from: Vec2,
    /// Its last position.
    pub at: Vec2,
    since: Duration,
    /// It carries at once, where a finger elsewhere rests first.
    pub(crate) grip: bool,
    /// The finger rested, and carries from here on.
    rested: bool,
    /// The finger went on before it had rested: it scrolls, until it is up.
    pub(crate) scrolls: bool,
}

/// What a press has become.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Turn {
    /// Nothing yet: let go of now it is a press.
    Waits,
    /// A finger has rested long enough and has not moved on.
    Rests,
    /// It takes along what it went down on.
    Carries,
    /// It moves the list.
    Scrolls,
}

impl Press {
    /// Start tracking one press. Only an explicit grip skips the touch hold.
    #[must_use]
    pub const fn new(pointer: PointerId, at: Vec2, grip: bool, now: Duration) -> Self {
        Self {
            pointer,
            from: at,
            at,
            since: now,
            grip,
            rested: false,
            scrolls: false,
        }
    }

    /// The pointer is at `to` now. By how much it went.
    pub fn goes(&mut self, to: Vec2) -> Vec2 {
        let by = to - self.at;
        self.at = to;
        by
    }

    /// Whether it is a finger that has been down for `hold`.
    pub(crate) fn is_down_for(&self, hold: Duration, now: Duration) -> bool {
        self.pointer.is_touch() && now.saturating_sub(self.since) >= hold
    }

    /// What it has become at `now`, where a finger rests for `hold` before it
    /// carries.
    pub fn turns(&mut self, now: Duration, hold: Duration) -> Turn {
        let far = self.at.distance(self.from);
        if self.scrolls {
            return Turn::Scrolls;
        }
        if self.pointer.is_touch() && !self.grip && !self.rested {
            if far > crate::ui_button::TOUCH_SLOP {
                self.scrolls = true;
                return Turn::Scrolls;
            }
            self.rested = now.saturating_sub(self.since) >= hold;
            return if self.rested {
                Turn::Rests
            } else {
                Turn::Waits
            };
        }
        if far > SLOP {
            Turn::Carries
        } else if self.rested {
            Turn::Rests
        } else {
            Turn::Waits
        }
    }
}

/// The mouse and the fingers as they are now.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Pointers<'w, 's> {
    mouse: Option<Res<'w, ButtonInput<MouseButton>>>,
    touches: Option<Res<'w, Touches>>,
    places: Query<'w, 's, (&'static PointerId, &'static PointerLocation)>,
}

impl Pointers<'_, '_> {
    /// Whether it is still down.
    #[must_use]
    pub fn holds(&self, pointer: PointerId) -> bool {
        match pointer {
            PointerId::Touch(id) => self
                .touches
                .as_ref()
                .is_some_and(|touches| touches.get_pressed(id).is_some()),
            _ => self
                .mouse
                .as_ref()
                .is_some_and(|mouse| mouse.pressed(MouseButton::Left)),
        }
    }

    /// Where it is, over whatever it is there; `None` for a finger that is up.
    #[must_use]
    pub fn at(&self, pointer: PointerId) -> Option<Vec2> {
        self.places
            .iter()
            .find(|(id, _)| **id == pointer)
            .and_then(|(_, place)| place.location())
            .map(|location| location.position)
    }

    /// Whether any finger is down.
    pub(crate) fn any_finger(&self) -> bool {
        self.touches
            .as_ref()
            .is_some_and(|touches| touches.iter().next().is_some())
    }

    /// Whether another finger is down beside it, or the system took it away.
    #[must_use]
    pub fn disturbs(&self, pointer: PointerId) -> bool {
        self.touches.as_ref().is_some_and(|touches| {
            let own = |id: u64| pointer == PointerId::Touch(id);
            touches.iter().any(|touch| !own(touch.id()))
                || touches.iter_just_canceled().any(|touch| own(touch.id()))
        })
    }
}

/// How far a list `view` high goes on in `delta` seconds while something is
/// carried at `pointer`, counted from its top: back near the upper edge, on
/// near the lower, and faster the nearer.
#[must_use]
pub fn edge_scroll(pointer: f32, view: f32, delta: f32) -> f32 {
    let push = if pointer < EDGE {
        (pointer - EDGE).max(-EDGE) / EDGE
    } else if pointer > view - EDGE {
        (pointer - view + EDGE).min(EDGE) / EDGE
    } else {
        0.0
    };
    push * SCROLL * delta
}

/// How many rows stand before the one that is carried, laid out in place
/// `from` and seen with its top at `at`, `high` high.
///
/// A row makes room once the carried one covers half of it, from whichever
/// side it comes. `rows` are all of them as they are laid out, the carried
/// one among them, each with its top and its height.
pub(crate) fn place_among(
    rows: impl Iterator<Item = (f32, f32)>,
    from: usize,
    (at, high): (f32, f32),
) -> usize {
    rows.enumerate()
        .filter(|(i, (top, height))| {
            let middle = top + height / 2.0;
            let edge = if *i > from { at + high } else { at };
            *i != from && middle < edge
        })
        .count()
}

/// One step of what is drawn `off` its place and wants to be `aim` off it.
pub(crate) fn glide(off: f32, aim: f32, step: f32) -> f32 {
    let next = off + (aim - off) * step;
    if (next - aim).abs() < 0.3 { aim } else { next }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(pointer: PointerId, grip: bool) -> Press {
        Press::new(pointer, Vec2::ZERO, grip, Duration::ZERO)
    }

    fn after(press: &mut Press, ms: u64, way: f32) -> Turn {
        press.goes(Vec2::new(0.0, way));
        press.turns(Duration::from_millis(ms), HOLD)
    }

    #[test]
    fn a_mouse_and_a_grip_carry_from_six_pixels_on() {
        for (pointer, grip) in [(PointerId::Mouse, false), (PointerId::Touch(1), true)] {
            let mut it = press(pointer, grip);
            assert_eq!(after(&mut it, 1000, 0.0), Turn::Waits, "{pointer:?}");
            assert_eq!(after(&mut it, 1010, 6.0), Turn::Waits);
            assert_eq!(after(&mut it, 1020, 6.5), Turn::Carries);
        }
    }

    #[test]
    fn a_finger_scrolls_unless_it_rested() {
        let mut it = press(PointerId::Touch(1), false);
        assert_eq!(after(&mut it, 100, 8.0), Turn::Waits);
        assert_eq!(after(&mut it, 120, 12.0), Turn::Scrolls);
        assert_eq!(after(&mut it, 900, 0.0), Turn::Scrolls, "until it is up");

        let mut it = press(PointerId::Touch(1), false);
        assert_eq!(after(&mut it, 170, 2.0), Turn::Waits);
        assert_eq!(after(&mut it, 180, 2.0), Turn::Rests);
        assert_eq!(after(&mut it, 200, 40.0), Turn::Carries);
    }

    #[test]
    fn a_list_goes_on_at_its_edges_only() {
        assert_eq!(edge_scroll(200.0, 400.0, 0.1), 0.0);
        assert_eq!(edge_scroll(-10.0, 400.0, 0.1), -52.0);
        assert_eq!(edge_scroll(380.0, 400.0, 0.1), 26.0);
    }

    #[test]
    fn a_row_makes_room_once_half_of_it_is_covered() {
        let rows = || [(0.0, 40.0), (40.0, 60.0), (100.0, 40.0)].into_iter();
        let place = |from, at| place_among(rows(), from, (at, 40.0));
        assert_eq!(place(0, 0.0), 0);
        assert_eq!(place(0, 29.0), 0, "69 of 70");
        assert_eq!(place(0, 31.0), 1);
        assert_eq!(place(0, 90.0), 2);
        assert_eq!(place(2, 71.0), 2, "from below its upper edge counts");
        assert_eq!(place(2, 69.0), 1);
        assert_eq!(place(2, 0.0), 0);
    }
}
