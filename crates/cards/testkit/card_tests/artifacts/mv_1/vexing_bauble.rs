//! `vexing_bauble.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// Only a spell no mana was spent on is countered.
#[test]
fn a_spell_for_nothing_is_countered() {
    let bauble = card_index("4514777d-0589-4631-978b-ff244167c176");
    let free = index::ORNITHOPTER;
    let paid = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(SEED, &[bauble], &[], &[free, paid], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    for (card, zone) in [(free, Zone::Graveyard), (paid, Zone::Battlefield)] {
        let spell = in_hand(&e, P0, card).unwrap();
        lk::cast_at(&mut e, P0, card, &[], &[]);
        assert_eq!(lk::zone_of(&e, spell), zone);
    }
}
