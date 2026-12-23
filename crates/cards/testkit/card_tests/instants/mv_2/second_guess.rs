//! Second Guess: the second spell of the turn, whoever cast the first.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b036eac6-60db-48ca-b6e1-b42afac959bd")
}

/// The first spell can't be countered with it, the second can.
#[test]
fn only_the_second_spell_is_a_target() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[], &[], &[bears, giant], &[card()]);
    for (spell, second) in [(bears, false), (giant, true)] {
        cast_with_floating(&mut e, P0, spell);
        let id = *e
            .state()
            .zones
            .list(ZoneLocation::Stack)
            .last()
            .expect("on the stack");
        kit::pass_once(&mut e);
        kit::float(&mut e, P1, &[(ManaColor::Blue, 2)]);
        assert_eq!(kit::castable(&e, P1, card()), second, "{spell:?}");
        if second {
            cast_with_floating(&mut e, P1, card());
            kit::aim(&mut e, &[id], &[]);
        }
        kit::settle(&mut e);
        assert_eq!(on_battlefield(&e, P0, spell).is_some(), !second);
    }
}
