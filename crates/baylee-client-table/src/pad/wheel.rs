//! The menu round the stick while it is held open
//! ([`baylee_client_core::padmap::wheel`] has its deeds).

use baylee_client_core::padmap::PadButton;
use baylee_client_core::padmap::reader::Heard;
use baylee_client_core::padmap::wheel::{WHEEL, wedge};
use baylee_client_core::prefs::Action;
use bevy::prelude::*;

/// How long the button is held before the menu is drawn. A press of Accept
/// with it held takes a whole group, and nothing should flash for that.
const OPENS_AFTER: f64 = 0.25;
/// How far the stick is pushed when it still counts as pushed.
const PUSHED: f32 = 0.35;

/// What the button is held for.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Held {
    /// The menu, which is not drawn yet, or the stick has been pushed since
    /// before: what it points at was a step of the cursor and chooses nothing.
    #[default]
    Waits,
    /// The menu is drawn and the stick has been in the middle.
    Chooses,
    /// Another button that was pressed meanwhile.
    Another,
}

/// The menu as it stands.
#[derive(Resource, Clone, Copy, PartialEq, Debug, Default)]
pub struct Wheel {
    /// Whether it is drawn.
    pub open: bool,
    /// The deed that is chosen.
    pub at: Option<usize>,
    since: Option<f64>,
    held: Held,
    /// The stick has not been back in the middle since.
    pushed: bool,
}

impl Wheel {
    /// Takes one frame and answers with the deed that was let go on: one that
    /// was pointed at after the menu was drawn and the stick had been in the
    /// middle, so that nothing is chosen that could not be read. `broke` says that the controller fell silent: it was unplugged or the window
    /// went behind another, which does nothing.
    pub(super) fn turn(
        &mut self,
        heard: &Heard,
        opens: PadButton,
        broke: bool,
        now: f64,
    ) -> Option<Action> {
        if broke {
            *self = Self::default();
            return None;
        }
        let pushed = heard.tilt.0.hypot(heard.tilt.1) >= PUSHED;
        if !heard.held.has(opens) {
            let deed = self.at;
            *self = Self {
                pushed: self.pushed && pushed,
                ..Self::default()
            };
            return deed.map(|at| WHEEL[at]);
        }
        let since = *self.since.get_or_insert(now);
        // Held for another button, it leaves the stick to the cursor.
        self.pushed = pushed && (self.pushed || self.held != Held::Another);
        if heard.pressed.iter().any(|button| button != opens) {
            self.held = Held::Another;
        }
        self.open = self.held != Held::Another && now - since >= OPENS_AFTER;
        if self.open && !pushed {
            self.held = Held::Chooses;
        }
        self.at = wedge(heard.tilt, self.at).filter(|_| self.held == Held::Chooses);
        None
    }

    /// Whether the directions are the menu's: while it is held open, and after
    /// it until the stick is back in the middle.
    pub(super) const fn has_the_stick(&self) -> bool {
        self.pushed || self.since.is_some() && !matches!(self.held, Held::Another)
    }
}

/// Whether a deed only opens something to be read. Every other one answers
/// what stands, or says how the next questions are answered.
pub(super) const fn only_opens(deed: Action) -> bool {
    matches!(
        deed,
        Action::ChatOpen | Action::ToggleLog | Action::ToggleBrowser
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::padmap::reader::Buttons;

    const OPENS: PadButton = PadButton::TriggerLeft;

    fn heard(held: bool, tilt: (f32, f32), pressed: Option<PadButton>) -> Heard {
        let with = |on: Option<PadButton>| on.into_iter().fold(Buttons::default(), Buttons::with);
        Heard {
            held: with(held.then_some(OPENS)),
            pressed: with(pressed),
            tilt,
            ..Heard::default()
        }
    }

    #[test]
    fn letting_go_does_what_the_stick_points_at() {
        let mut wheel = Wheel::default();
        let mut now = 10.0;
        let mut turn = |wheel: &mut Wheel, heard: Heard| {
            now += 0.1;
            wheel.turn(&heard, OPENS, false, now)
        };
        assert_eq!(turn(&mut wheel, heard(true, (0.0, 0.0), Some(OPENS))), None);
        assert!(!wheel.open, "not at once");
        for _ in 0..3 {
            turn(&mut wheel, heard(true, (0.0, 0.0), None));
        }
        assert!(wheel.open && wheel.at.is_none());
        turn(&mut wheel, heard(true, (1.0, 0.0), None));
        assert_eq!(wheel.at, Some(2));
        let done = turn(&mut wheel, heard(false, (1.0, 0.0), None));
        assert_eq!(done, Some(Action::AutoPassStack));
        // The stick is still pushed, and that is no step of the cursor.
        assert!(!wheel.open && wheel.has_the_stick());
        assert_eq!(turn(&mut wheel, heard(false, (1.0, 0.0), None)), None);
        assert!(wheel.has_the_stick());
        turn(&mut wheel, heard(false, (0.0, 0.0), None));
        assert!(!wheel.has_the_stick());
    }

    /// The button is what takes whole groups too, and the stick may be pushed
    /// as it goes down: nothing is chosen that the player has not seen drawn.
    #[test]
    fn a_stick_that_was_pushed_before_the_menu_stood_chooses_nothing() {
        for frames in [0, 1, 20] {
            let mut wheel = Wheel::default();
            let mut now = 1.0;
            let mut turn = |wheel: &mut Wheel, heard: Heard| {
                now += 0.05;
                wheel.turn(&heard, OPENS, false, now)
            };
            turn(&mut wheel, heard(true, (1.0, 0.0), Some(OPENS)));
            for _ in 0..frames {
                turn(&mut wheel, heard(true, (1.0, 0.0), None));
            }
            assert_eq!(wheel.at, None, "{frames}");
            assert_eq!(wheel.open, frames == 20);
            let after = turn(&mut wheel, heard(false, (1.0, 0.0), None));
            assert_eq!(after, None, "{frames}");
        }
        let mut wheel = Wheel::default();
        for (at, tilt) in [(1.0, 1.0), (2.0, 1.0), (2.1, 0.0), (2.2, 1.0)] {
            wheel.turn(&heard(true, (tilt, 0.0), None), OPENS, false, at);
        }
        assert_eq!(wheel.at, Some(2), "back in the middle it counts");
    }

    /// Held for another button, it leaves the stick to the cursor once that
    /// was in the middle.
    #[test]
    fn held_for_another_button_the_stick_walks_on() {
        let mut wheel = Wheel::default();
        let south = Some(PadButton::South);
        for (tilt, pressed, wheels) in [
            (1.0, Some(OPENS), true),
            (1.0, south, true),
            (0.0, None, false),
            (1.0, None, false),
        ] {
            wheel.turn(&heard(true, (tilt, 0.0), pressed), OPENS, false, 1.0);
            assert_eq!(wheel.has_the_stick(), wheels, "{tilt} {pressed:?}");
        }
    }

    #[test]
    fn the_middle_another_button_and_a_lost_controller_do_nothing() {
        for (last, broke) in [
            (heard(true, (0.0, 0.0), None), false),
            (heard(true, (1.0, 0.0), Some(PadButton::South)), false),
            (heard(true, (1.0, 0.0), None), true),
        ] {
            let mut wheel = Wheel::default();
            for (at, tilt) in [(1.0, 0.0), (1.4, 0.0), (1.5, 1.0)] {
                wheel.turn(&heard(true, (tilt, 0.0), None), OPENS, false, at);
            }
            assert_eq!(wheel.at, Some(2));
            assert_eq!(wheel.turn(&last, OPENS, broke, 1.6), None);
            let after = heard(false, (0.0, 0.0), None);
            assert_eq!(wheel.turn(&after, OPENS, false, 1.7), None, "{last:?}");
        }
    }
}
