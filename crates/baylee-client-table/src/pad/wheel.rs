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

/// The menu as it stands.
#[derive(Resource, Clone, Copy, PartialEq, Debug, Default)]
pub struct Wheel {
    /// Whether it is drawn.
    pub open: bool,
    /// The deed that is chosen.
    pub at: Option<usize>,
    since: Option<f64>,
    /// Another button was pressed meanwhile: it was held for that.
    spent: bool,
    /// The stick has not been back in the middle since.
    pushed: bool,
}

impl Wheel {
    /// Takes one frame and answers with the deed that was let go on. `broke`
    /// says that the controller fell silent: it was unplugged or the window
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
            let deed = self.at.filter(|_| !self.spent && self.since.is_some());
            *self = Self {
                pushed: self.pushed && pushed,
                ..Self::default()
            };
            return deed.map(|at| WHEEL[at]);
        }
        let since = *self.since.get_or_insert(now);
        self.pushed = pushed;
        self.spent |= heard.pressed.iter().any(|button| button != opens);
        self.at = wedge(heard.tilt, self.at).filter(|_| !self.spent);
        self.open = !self.spent && (self.at.is_some() || now - since >= OPENS_AFTER);
        None
    }

    /// Whether the directions are the menu's: while it is held open, and after
    /// it until the stick is back in the middle.
    pub(super) const fn has_the_stick(&self) -> bool {
        self.pushed || self.since.is_some() && !self.spent
    }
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

    #[test]
    fn the_middle_another_button_and_a_lost_controller_do_nothing() {
        for (last, broke) in [
            (heard(true, (0.0, 0.0), None), false),
            (heard(true, (1.0, 0.0), Some(PadButton::South)), false),
            (heard(true, (1.0, 0.0), None), true),
        ] {
            let mut wheel = Wheel::default();
            wheel.turn(&heard(true, (1.0, 0.0), Some(OPENS)), OPENS, false, 1.0);
            assert_eq!(wheel.at, Some(2));
            assert_eq!(wheel.turn(&last, OPENS, broke, 1.1), None);
            let after = heard(false, (0.0, 0.0), None);
            assert_eq!(wheel.turn(&after, OPENS, false, 1.2), None, "{last:?}");
        }
    }
}
