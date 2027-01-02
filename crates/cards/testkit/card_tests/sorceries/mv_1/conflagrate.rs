//! `conflagrate.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Flashback—{R}{R}, Discard X cards": the cards discarded are the X its
/// damage is divided by, and the card is exiled.
#[test]
fn flashback_divides_as_much_damage_as_cards_were_discarded() {
    let conflagrate = card_index("0de0bc10-9699-47f9-bb98-b5bac2063756");
    let forest = basic_forest();
    let mut e = lk::game_now(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[conflagrate, forest, forest, forest, forest],
        &[],
    );
    let spell = lk::into_graveyard(&mut e, P0, conflagrate);
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let (held, life) = (lk::cards_in_hand(&e, P0), lk::life(&e, P1));
    lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    lk::cast_card(&mut e, P0, spell, &[3, 2], &[bears], &[P1]);
    assert_eq!(lk::cards_in_hand(&e, P0), held - 3);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(lk::life(&e, P1), life - 1);
    assert_eq!(lk::zone_of(&e, spell), Zone::Exile);
}
