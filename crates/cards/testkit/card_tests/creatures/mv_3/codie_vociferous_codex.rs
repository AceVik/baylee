//! Codie prohibits permanent spells only.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::{
    generated::index::{DIVINATION, GRIZZLY_BEARS},
    preset::RULES_REVISION,
};

#[test]
fn codie_still_lets_you_cast_a_sorcery() {
    let codie = card_index("67a9357c-4713-4e01-a60d-532bf0dd80b6");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[codie],
            &[],
            &[DIVINATION, GRIZZLY_BEARS],
            &[],
        );
        lk::float(
            &mut e,
            lk::P0,
            &[(ManaColor::Blue, 3), (ManaColor::Green, 2)],
        );
        assert!(!lk::castable(&e, lk::P0, GRIZZLY_BEARS));
        assert_eq!(lk::castable(&e, lk::P0, DIVINATION), revision >= 9);
        if revision >= 9 {
            lk::cast_until_asked(&mut e, lk::P0, DIVINATION);
            assert_eq!(lk::cards_in_hand(&e, lk::P0), 3);
        }
    }
}
