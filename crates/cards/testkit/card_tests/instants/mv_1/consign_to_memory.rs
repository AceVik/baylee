//! `consign_to_memory.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "Target triggered ability or colorless spell": an artifact spell is one, a
/// green spell is none.
#[test]
fn a_colorless_spell_is_countered_and_a_green_one_is_not() {
    let consign = card_index("16c39265-72d9-4c86-a961-8dd38ff9adcd");
    for (what, reached) in [(index::ORNITHOPTER, true), (index::GRIZZLY_BEARS, false)] {
        let mut e = lk::game_now(SEED, &[], &[], &[consign, what], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        cast_with_floating(&mut e, P0, what);
        let spell = e.state().zones.list(ZoneLocation::Stack)[0];
        lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        assert_eq!(lk::castable(&e, P0, consign), reached);
        if reached {
            let card = in_hand(&e, P0, consign).unwrap();
            lk::cast_card(&mut e, P0, card, &[0], &[spell], &[]);
            lk::settle(&mut e);
            assert_eq!(lk::zone_of(&e, spell), Zone::Graveyard);
        }
    }
}
