//! Camellia, the Seedmiser, played: a Food eaten or foraged brings a Squirrel, three cards from a graveyard do not.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("312c7a7b-2084-42b0-9b13-0a6d3e43a73d")
}

#[test]
fn a_food_foraged_away_brings_a_squirrel_that_gets_the_counter_too() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::SQUIRREL_MOB, index::GOLDEN_EGG, gray_ogre()],
        &[],
        &[],
        &[],
    );
    let camellia = kit::obj(&e, P0, card());
    let mob = kit::obj(&e, P0, index::SQUIRREL_MOB);
    let ogre = kit::obj(&e, P0, gray_ogre());
    let menace = baylee_cards_dsl::KeywordSet::MENACE;
    assert!(keywords(&e, mob).contains(menace) && keywords(&e, camellia).contains(menace));
    assert!(!keywords(&e, ogre).contains(menace), "no Squirrel");
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, P0, card(), 2);
    kit::settle(&mut e);
    let squirrels = tokens_of(&e, P0);
    assert_eq!(squirrels.len(), 1, "one Food, one Squirrel");
    assert!(keywords(&e, squirrels[0]).contains(menace));
    assert_eq!(
        pt(&e, squirrels[0]),
        (2, 2),
        "its trigger resolved before the ability"
    );
    assert_eq!(counters_on(&e, mob, baylee_cards_dsl::CounterKind::P1P1), 1);
    assert_eq!(
        counters_on(&e, camellia, baylee_cards_dsl::CounterKind::P1P1),
        0,
        "each other Squirrel"
    );
    assert_eq!(
        counters_on(&e, ogre, baylee_cards_dsl::CounterKind::P1P1),
        0
    );
}

#[test]
fn another_player_eats_without_her() {
    let mut e = kit::game_now(SEED, &[card()], &[index::GOLDEN_EGG], &[], &[]);
    kit::to_step(&mut e, P1, Step::Main);
    kit::float(&mut e, P1, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, P1, index::GOLDEN_EGG, 2);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 23, "the Food was eaten");
    assert!(tokens_of(&e, P0).is_empty(), "you did not sacrifice it");
}
