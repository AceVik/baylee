//! Skyclave Shade, played: a land calls it back from the graveyard for the turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("2345b243-ed0d-4556-8017-d533db1fbc74")
}

#[test]
fn a_land_lets_the_shade_be_cast_from_the_graveyard_and_kicked() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), plains()], &[]);
    let shade = kit::into_graveyard(&mut e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    let may = |e: &Engine<RegistryLookup>| match e.pending() {
        Pending::Priority { legal, .. } => legal.castable.contains(&shade),
        other => panic!("priority, got {other:?}"),
    };
    assert!(!may(&e), "no land yet");
    let land = in_hand(&e, P0, plains()).unwrap();
    e.apply(P0, PlayerAction::PlayLand { card: land }).unwrap();
    kit::settle(&mut e);
    assert!(may(&e));
    e.apply(P0, PlayerAction::CastSpell { card: shade })
        .unwrap();
    kit::resolve_with(&mut e, &[]);
    let shade = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, shade), (5, 3), "a 3/1, kicked with the five mana");
}

#[test]
fn the_leave_ends_with_the_turn() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), plains()], &[]);
    let shade = kit::into_graveyard(&mut e, P0, card());
    let land = in_hand(&e, P0, plains()).unwrap();
    e.apply(P0, PlayerAction::PlayLand { card: land }).unwrap();
    kit::settle(&mut e);
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority")
    };
    assert!(!legal.castable.contains(&shade));
}
