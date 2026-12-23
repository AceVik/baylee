//! Draco: each basic land type takes two off its price and off its upkeep.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("6157ade6-9037-4339-869b-493fdee71dcf")
}

/// "This spell costs {2} less to cast for each basic land type among lands you control. […] At the
/// beginning of your upkeep, sacrifice this creature unless you pay {10}. This cost is reduced by
/// {2} for each basic land type among lands you control."
#[test]
fn three_basic_land_types_take_six_off_both_costs() {
    let lands = [forest(), forest(), plains(), island()];
    let mut e = kit::game_now(SEED, &lands, &[swamp()], &[card()], &[]);
    assert_eq!(tap_all_mana(&mut e, P0), 4);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    assert!(!kit::castable(&e, P0, card()), "it costs ten here");
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let draco = kit::obj(&e, P0, card());
    assert_eq!(kit::pool_total(&e, P0), 0);

    kit::next_main(&mut e, P1);
    kit::to_step(&mut e, P0, Step::Upkeep);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, draco), Zone::Battlefield, "paid, kept");
    assert_eq!(kit::pool_total(&e, P0), 1, "four of the ten were owed");

    kit::next_main(&mut e, P1);
    kit::until_asked(&mut e);
    kit::yes_no(&mut e, false);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, draco), Zone::Graveyard, "not paid");
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
