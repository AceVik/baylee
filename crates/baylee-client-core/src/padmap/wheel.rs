//! The menu round the stick: eight deeds of the table, one for each way a
//! stick can be pushed. It is open while the button behind on the left is
//! held, the stick chooses, and letting go of the button does it. With the
//! stick back in the middle nothing is chosen, which is how the menu is left.

use crate::i18n::{Lang, Phrase};
use crate::prefs::Action;
use crate::social::ChatPhrase;

/// The deeds, clockwise from the top. What the game goes on by lies above and
/// to the right, what is opened to be read below and to the left.
pub const WHEEL: [Action; 8] = [
    Action::HoldForStack,
    Action::HoldForTurn,
    Action::AutoPassStack,
    Action::AutoPassTurns,
    Action::Remember,
    Action::ChatOpen,
    Action::ToggleLog,
    Action::ToggleBrowser,
];

/// What a deed is called in the menu: two short lines at most. What opens a
/// panel has the panel's name, the rest what the list of keys calls it.
#[must_use]
pub fn name(deed: Action, lang: Lang) -> &'static str {
    match deed {
        Action::ChatOpen => ChatPhrase::ChatTitle.text(lang),
        Action::ToggleLog => Phrase::GameLogTitle.text(lang),
        Action::ToggleBrowser => Phrase::ShelfZones.text(lang),
        deed => deed.label().text(lang),
    }
}

/// What a deed does, in the few words the middle of the menu has room for.
#[must_use]
pub fn does(deed: Action) -> Option<Phrase> {
    Some(match deed {
        Action::HoldForStack => Phrase::WheelStackDoes,
        Action::HoldForTurn => Phrase::WheelTurnDoes,
        Action::AutoPassStack => Phrase::WheelPassStackDoes,
        Action::AutoPassTurns => Phrase::WheelPassTurnsDoes,
        Action::Remember => Phrase::WheelRememberDoes,
        Action::ChatOpen => Phrase::WheelChatDoes,
        Action::ToggleLog => Phrase::WheelLogDoes,
        Action::ToggleBrowser => Phrase::WheelZonesDoes,
        _ => return None,
    })
}

/// How far a stick is pushed before it chooses, and how far it must be back
/// before it no longer does.
const CHOOSES: f32 = 0.55;
const LETS_GO: f32 = 0.35;
/// How far past the edge of a wedge the stick goes before the next one has it,
/// in eighths of the circle: at the edge itself a hand would flicker.
const STAYS: f32 = 0.62;

/// The wedge the stick points at. `was` is the one chosen before.
#[must_use]
pub fn wedge((x, y): (f32, f32), was: Option<usize>) -> Option<usize> {
    let far = x.hypot(y);
    if far < if was.is_some() { LETS_GO } else { CHOOSES } {
        return None;
    }
    // Eighths, clockwise from straight up.
    let eighths = (x.atan2(y) / std::f32::consts::FRAC_PI_4).rem_euclid(8.0);
    if let Some(was) = was {
        #[allow(clippy::cast_precision_loss)] // one of eight
        let aside = (eighths - was as f32 + 4.0).rem_euclid(8.0) - 4.0;
        if aside.abs() < STAYS {
            return Some(was);
        }
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 8
    let nearest = eighths.round() as usize;
    Some(nearest % 8)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The middle says in three short lines what the chosen deed does.
    #[test]
    fn every_deed_says_what_it_does_in_few_words() {
        for lang in Lang::ALL {
            for deed in WHEEL {
                let says = does(deed).expect("a sentence").text(lang);
                assert!(says.chars().count() <= 44, "{lang:?}: {says}");
            }
        }
    }

    /// Two lines of a wedge hold some thirty-six letters.
    #[test]
    fn a_deeds_name_is_short_in_every_language() {
        for lang in Lang::ALL {
            for deed in WHEEL {
                let name = name(deed, lang);
                assert!(name.chars().count() <= 36, "{lang:?}: {name}");
                let longest = name
                    .split([' ', '-'])
                    .map(|word| word.chars().count())
                    .max();
                assert!(longest <= Some(16), "{lang:?}: {name}");
            }
        }
    }

    #[test]
    fn each_way_is_a_deed_of_its_own() {
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let ways = [
            (0.0, 1.0),
            (half, half),
            (1.0, 0.0),
            (half, -half),
            (0.0, -1.0),
            (-half, -half),
            (-1.0, 0.0),
            (-half, half),
        ];
        for (at, way) in ways.into_iter().enumerate() {
            assert_eq!(wedge(way, None), Some(at), "{way:?}");
        }
        let different: std::collections::BTreeSet<_> =
            WHEEL.iter().map(|deed| format!("{deed:?}")).collect();
        assert_eq!(different.len(), WHEEL.len());
    }

    #[test]
    fn a_wedge_keeps_the_stick_at_its_edge_and_the_middle_chooses_nothing() {
        assert_eq!(wedge((0.3, 0.3), None), None);
        assert_eq!(wedge((0.0, 0.4), Some(0)), Some(0));
        assert_eq!(wedge((0.0, 0.2), Some(0)), None);
        // Just past the edge to the right of the first wedge.
        let past = (0.46_f32, 0.88_f32);
        assert_eq!(wedge(past, None), Some(1));
        assert_eq!(wedge(past, Some(0)), Some(0));
        assert_eq!(wedge((0.6, 0.8), Some(0)), Some(1));
        // Round the top from the last one.
        assert_eq!(wedge((-0.46, 0.88), Some(0)), Some(0));
        assert_eq!(wedge((-0.05, 1.0), Some(7)), Some(0));
    }
}
