//! Kaya, Ghost Assassin, played: she hides herself or somebody else until your upkeep.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5e4c81b9-a31e-45e6-983f-30f11b8a05c0")
}

fn hide(pick: usize) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let mut e = kit::game_now(SEED, &[card()], &[gray_ogre()], &[], &[]);
    let kaya = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P1, gray_ogre());
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: kaya,
            ability_index: 0,
        },
    )
    .unwrap();
    kit::aim(&mut e, &[ogre], &[]);
    pass_until(&mut e, |e| !matches!(e.pending(), Pending::Priority { .. }));
    let Pending::ChooseMode { player, .. } = e.pending().clone() else {
        panic!("Kaya or the target, got {:?}", e.pending())
    };
    assert_eq!(player, P0);
    e.apply(player, PlayerAction::ChooseMode(pick)).unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 18);
    (e, kaya, ogre)
}

#[test]
fn she_hides_and_is_back_at_your_upkeep_with_new_loyalty() {
    let (mut e, kaya, ogre) = hide(0);
    assert_eq!(kit::zone_of(&e, kaya), Zone::Exile);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, kaya), Zone::Battlefield);
    assert_eq!(
        counters_on(&e, kaya, baylee_cards_dsl::CounterKind::Loyalty),
        5
    );
}

#[test]
fn the_creature_returns_under_its_owners_control() {
    let (mut e, kaya, ogre) = hide(1);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
    assert_eq!(kit::zone_of(&e, kaya), Zone::Battlefield);
    kit::next_main(&mut e, P1);
    assert_eq!(
        kit::zone_of(&e, ogre),
        Zone::Exile,
        "not at the opponent's upkeep"
    );
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
    assert_eq!(e.state().object(ogre).unwrap().controller, P1);
}

#[test]
fn the_other_two_abilities_drain_and_take_a_card() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[gray_ogre()]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (22, 18));
    kit::next_main(&mut e, P0);
    let (mine, theirs) = (kit::cards_in_hand(&e, P0), kit::cards_in_hand(&e, P1));
    let kaya = kit::obj(&e, P0, card());
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: kaya,
            ability_index: 2,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, P1);
    kit::choose(&mut e, &options[..1]);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), mine + 1);
    assert_eq!(kit::cards_in_hand(&e, P1), theirs - 1);
}
