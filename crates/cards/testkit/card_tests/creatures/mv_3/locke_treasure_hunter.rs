//! `locke_treasure_hunter.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// A milled land makes a Treasure, and one spell among the milled cards may be
/// cast, whoever milled it.
#[test]
fn a_milled_spell_may_be_cast_this_turn() {
    let locke = card_index("a800bec4-bacc-43f9-a773-dd795959935b");
    let (forest, bolt) = (basic_forest(), index::LIGHTNING_BOLT);
    let mut e = lk::game_now(SEED, &[locke], &[], &[forest], &[bolt]);
    lk::put_on_top(&mut e, P0, forest);
    let milled = lk::put_on_top(&mut e, P1, bolt);
    let attacker = lk::obj(&e, P0, locke);
    lk::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(attacker, Defender::Player(P1))],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::token_names(&e, P0), ["Treasure"]);
    assert_eq!(lk::zone_of(&e, milled), Zone::Graveyard);
    let life = lk::life(&e, P1);
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_card(&mut e, P0, milled, &[], &[], &[P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, P1), life - 3);
}
