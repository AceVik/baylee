//! Grand Master of Flowers, played: a Dragon God at seven loyalty, and a creature kept still.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1f3dbc53-4075-40b8-b70d-ce74d3ff5f6d")
}

#[test]
fn with_seven_loyalty_he_is_a_dragon_god() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let master = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, master, baylee_cards_dsl::CounterKind::Loyalty, 6);
    let types =
        |e: &Engine<RegistryLookup>| e.state().object(master).unwrap().characteristics().types;
    assert!(!types(&e).contains(TypeSet::CREATURE), "six are too few");
    kit::use_ability(&mut e, P0, card(), 4, &[], &[]);
    assert!(types(&e).contains(TypeSet::CREATURE) && !types(&e).contains(TypeSet::PLANESWALKER));
    assert_eq!(pt(&e, master), (7, 7));
    let has = keywords(&e, master);
    assert!(has.contains(baylee_cards_dsl::KeywordSet::FLYING));
    assert!(has.contains(baylee_cards_dsl::KeywordSet::INDESTRUCTIBLE));
}

#[test]
fn the_target_neither_attacks_nor_blocks_until_your_next_turn() {
    let mut e = kit::game_now(
        SEED,
        &[card(), ornithopter()],
        &[gray_ogre(), serra_angel()],
        &[],
        &[],
    );
    let ogre = kit::obj(&e, P1, gray_ogre());
    let angel = kit::obj(&e, P1, serra_angel());
    let thopter = kit::obj(&e, P0, ornithopter());
    activate(&mut e, P0, card(), 3);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target, got {:?}", e.pending())
    };
    assert!(
        options.contains(&ogre) && !options.contains(&angel),
        "vigilance is out of reach"
    );
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    let blocks = kit::attack(&mut e, &[thopter]);
    assert!(!blocks.iter().any(|b| b.blocker == ogre));
    kit::block(&mut e, &[]);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    let able = kit::attackers_offered(&mut e);
    assert!(able.contains(&angel) && !able.contains(&ogre));
}

#[test]
fn the_monk_is_found_in_the_graveyard_too() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[index::MONK_OF_THE_OPEN_HAND, gray_ogre()],
        &[],
    );
    let monk = kit::into_graveyard(&mut e, P0, index::MONK_OF_THE_OPEN_HAND);
    let ogre = kit::into_graveyard(&mut e, P0, gray_ogre());
    activate(&mut e, P0, card(), 4);
    kit::resolve_with(&mut e, &[ogre, monk]);
    assert_eq!(kit::zone_of(&e, monk), Zone::Hand);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
}
