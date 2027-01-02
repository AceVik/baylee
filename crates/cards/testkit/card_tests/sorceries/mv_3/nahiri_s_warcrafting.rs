//! `nahiri_s_warcrafting.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Five damage to a 2/2 is three too much: one of three cards is exiled and
/// can be played this turn, and no longer.
#[test]
fn the_excess_damage_is_how_many_cards_are_seen() {
    let warcrafting = card_index("48838239-bec4-4a57-9858-425f0a937dc9");
    let bolt = index::LIGHTNING_BOLT;
    let mut e = lk::game_now(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[warcrafting, bolt],
        &[],
    );
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let bolt = lk::put_on_top(&mut e, P0, bolt);
    let life = lk::life(&e, P1);
    lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, P0, warcrafting);
    lk::aim(&mut e, &[bears], &[]);
    lk::go_on(&mut e);
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        panic!("three cards were expected, got {:?}", e.pending());
    };
    assert_eq!((options.len(), min, max), (3, 0, 1));
    lk::choose(&mut e, &[bolt]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    lk::cast_card(&mut e, P0, bolt, &[], &[], &[P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, P1), life - 3);
}
