//! Liliana, Waker of the Dead, played: all three abilities.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e0df8e2a-96d2-4e4d-b065-aa2e162abbfe")
}

#[test]
fn everybody_discards_and_an_empty_hand_costs_three_life() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[gray_ogre()], &[plains()]);
    let ogre = in_hand(&e, P0, gray_ogre()).unwrap();
    let land = in_hand(&e, P1, plains()).unwrap();
    activate(&mut e, P0, card(), 0);
    kit::resolve_with(&mut e, &[ogre, land]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, land), Zone::Graveyard);
    assert_eq!(kit::life(&e, P1), 20, "a card went");

    let mut e = kit::game_now(SEED, &[card()], &[], &[gray_ogre()], &[]);
    let ogre = in_hand(&e, P0, gray_ogre()).unwrap();
    for held in e.state().zones.list(ZoneLocation::Hand(P1)).clone() {
        let held = e.state().object(held).unwrap().card.unwrap().index;
        kit::into_graveyard(&mut e, P1, held);
    }
    activate(&mut e, P0, card(), 0);
    kit::resolve_with(&mut e, &[ogre]);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 17));
}

#[test]
fn the_graveyard_measures_the_shrinking() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[serra_angel()],
        &[plains(), gray_ogre(), ornithopter()],
        &[],
    );
    let angel = kit::obj(&e, P1, serra_angel());
    for dead in [plains(), gray_ogre(), ornithopter()] {
        kit::into_graveyard(&mut e, P0, dead);
    }
    kit::use_ability(&mut e, P0, card(), 1, &[angel], &[]);
    assert_eq!(pt(&e, angel), (1, 1), "a 4/4 less three cards");
}

#[test]
fn the_emblem_raises_from_any_graveyard_with_haste() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[gray_ogre()]);
    let ogre = kit::into_graveyard(&mut e, P1, gray_ogre());
    let liliana = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, liliana, baylee_cards_dsl::CounterKind::Loyalty, 7);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[ogre], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let raised = kit::obj(&e, P0, gray_ogre());
    assert_eq!(e.state().object(raised).unwrap().controller, P0);
    assert!(keywords(&e, raised).contains(baylee_cards_dsl::KeywordSet::HASTE));
    assert!(kit::attackers_offered(&mut e).contains(&raised));
}
