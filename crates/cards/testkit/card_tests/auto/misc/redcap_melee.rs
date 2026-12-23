//! Redcap Melee, played: "Redcap Melee deals 4 damage to target creature or
//! planeswalker. If a nonred permanent is dealt damage this way, you sacrifice
//! a land."
//!
//! A token is a permanent like any other. Below rules revision 6 the card
//! counted only nonred cards.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

/// Whether the land is sacrificed once Redcap Melee has hit `other` of player 1,
/// or without one a white Soldier token of player 0.
#[track_caller]
fn costs_a_land(revision: u16, other: Option<CardIndex>) -> bool {
    let redcap = card_index("1b78aa71-b554-45dc-a737-52cd74c3e7f1");
    let mut e = lk::game_at(
        revision,
        SEED,
        &[forest()],
        other.as_slice(),
        &[redcap, index::RAISE_THE_ALARM],
        &[],
    );
    lk::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 5)));
    let land = lk::obj(&e, P0, forest());
    let target = if let Some(card) = other {
        lk::obj(&e, P1, card)
    } else {
        lk::cast_at(&mut e, P0, index::RAISE_THE_ALARM, &[], &[]);
        tokens_of(&e, P0)[0]
    };
    cast_with_floating(&mut e, P0, redcap);
    lk::aim(&mut e, &[target], &[]);
    lk::resolve_with(&mut e, &[land]);
    lk::zone_of(&e, land) == Zone::Graveyard
}

#[test]
fn redcap_melee_costs_a_land_for_a_nonred_token_as_well() {
    assert!(costs_a_land(6, None), "a white token is a nonred permanent");
    assert!(!costs_a_land(5, None), "a game from before the fix");
    for revision in [5, 6] {
        for (card, land_goes, kind) in [
            (index::SERRA_ANGEL, true, "a white creature"),
            (index::ORNITHOPTER, true, "a colorless creature"),
            (index::JACE_BELEREN, true, "a blue planeswalker"),
            (index::HILL_GIANT, false, "a red creature"),
            (index::BOROS_SWIFTBLADE, false, "a red and white creature"),
        ] {
            assert_eq!(
                costs_a_land(revision, Some(card)),
                land_goes,
                "{kind} at revision {revision}"
            );
        }
    }
}
