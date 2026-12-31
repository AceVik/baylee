#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_delayed_trigger_remembers_two_copies() {
    for revision in [8, RULES_REVISION] {
        let card = index::STORM_KING_S_THUNDER;
        let mut e = lk::game_at(revision, SEED, &[], &[], &[card, index::DIVINATION], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Red, 5)]);
        lk::announce(&mut e, P0, card, 0, 2, &[], &[]);
        lk::settle(&mut e);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
        let before = lk::cards_in_hand(&e, P0);
        lk::cast_at(&mut e, P0, index::DIVINATION, &[], &[]);
        assert_eq!(
            lk::cards_in_hand(&e, P0),
            before + if revision >= 9 { 5 } else { 1 }
        );
    }
}
