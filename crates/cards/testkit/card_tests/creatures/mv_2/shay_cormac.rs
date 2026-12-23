//! Shay Cormac: takes hexproof, protection, ward and their kin from opposing
//! permanents, and marks what its controller aims at.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("95892392-2ed3-4c1a-bbaa-4083f526769c")
}

/// Knight of Grace has hexproof from black, White Knight protection from
/// black: Terror may aim at neither until the ability has resolved.
#[test]
fn opposing_permanents_lose_what_shields_them() {
    let theirs = [index::KNIGHT_OF_GRACE, index::WHITE_KNIGHT];
    let hand = [index::TERROR];
    let mut e = kit::game_now(SEED, &[card()], &theirs, &hand, &[]);
    let grace = kit::obj(&e, P1, index::KNIGHT_OF_GRACE);
    let white = kit::obj(&e, P1, index::WHITE_KNIGHT);
    let shay = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    assert!(
        !kit::castable(&e, P0, index::TERROR),
        "Shay is black, and they are shielded"
    );
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert!(kit::castable(&e, P0, index::TERROR));
    cast_with_floating(&mut e, P0, index::TERROR);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is owed, got {:?}", e.pending());
    };
    assert!(options.contains(&grace) && options.contains(&white));
    kit::aim(&mut e, &[white], &[]);
    pass_until(&mut e, |e| {
        counters_on(e, white, baylee_cards_dsl::counters::BOUNTY) == 1
    });
    assert_eq!(
        kit::zone_of(&e, white),
        Zone::Battlefield,
        "the trigger is first"
    );
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, white), Zone::Graveyard);
    assert_eq!(pt(&e, shay), (3, 3), "a bounty died");
}

/// Waterfall Aerialist has ward {2}: after the ability it triggers no more.
#[test]
fn ward_is_lost_until_end_of_turn() {
    let hand = [index::SHOCK, index::SHOCK];
    let theirs = [index::WATERFALL_AERIALIST];
    let mut e = kit::game_now(SEED, &[card()], &theirs, &hand, &[]);
    let bird = kit::obj(&e, P1, index::WATERFALL_AERIALIST);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Red, 1)],
    );
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[bird], &[]);
    assert_eq!(
        kit::zone_of(&e, bird),
        Zone::Graveyard,
        "nothing had to be paid"
    );
}
