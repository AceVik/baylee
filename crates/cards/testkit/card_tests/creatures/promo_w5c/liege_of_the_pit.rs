//! `cards/sets/2006/src/tsp/liege_of_the_pit.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn liege_of_the_pit() -> CardIndex {
    card_index("fd775874-0182-46b1-8624-267bdc4e8075")
}

#[test]
fn liege_of_the_pit_sacrifices_other_creature_or_deals_seven_to_controller() {
    let mut e = lk::game(
        SEED,
        &[liege_of_the_pit(), llanowar_elves()],
        &[],
        &[],
        &[],
    );
    let liege = lk::obj(&e, lk::P0, liege_of_the_pit());
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    assert!(keywords(&e, liege).contains(KeywordSet::FLYING));
    assert!(keywords(&e, liege).contains(KeywordSet::TRAMPLE));

    // Upkeep 1: has another creature -> sacrifice Llanowar Elves (cannot choose Liege itself).
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![elf]);
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![elf] })
        .unwrap();
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(lk::life(&e, lk::P0), 20);
    assert!(in_graveyard(&e, lk::P0, llanowar_elves()).is_some());

    // Upkeep 2: no other creature -> Liege deals 7 damage to controller.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(lk::life(&e, lk::P0), 13);
}

#[test]
fn liege_of_the_pit_morphs_face_up_for_four_black() {
    let mut e = lk::game(
        SEED,
        &[swamp(), swamp(), swamp()],
        &[],
        &[liege_of_the_pit()],
        &[],
    );
    cast_from_hand(&mut e, lk::P0, liege_of_the_pit());
    let slot = choose_cast_kind(&e, CastModeKind::Disguise);
    e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    lk::settle(&mut e);

    let liege = lk::obj(&e, lk::P0, liege_of_the_pit());
    assert_eq!(pt(&e, liege), (2, 2));
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: liege,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert_eq!(pt(&e, liege), (7, 7));
}
