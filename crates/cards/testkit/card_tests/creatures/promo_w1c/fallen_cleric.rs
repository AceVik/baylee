//! `cards/creatures/ons/fallen_cleric.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn fallen_cleric() -> CardIndex {
    card_index("7330201a-41ff-44bf-a623-2ed062878c58")
}

fn daunting_defender() -> CardIndex {
    card_index("618f29e1-0ea0-4457-91a6-7210f7619c9a")
}

/// Fallen Cleric ({4}{B} 4/2 Zombie Cleric):
/// "Protection from Clerics"
/// "Morph {4}{B}"
#[test]
fn fallen_cleric_cannot_be_blocked_by_clerics_and_prevents_cleric_damage() {
    let mut e = lk::game(
        SEED,
        &[fallen_cleric()],
        &[daunting_defender(), grizzly_bears()],
        &[],
        &[],
    );
    let fallen = lk::obj(&e, lk::P0, fallen_cleric());
    let defender = lk::obj(&e, lk::P1, daunting_defender());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, fallen), (4, 2));

    let offer = lk::attack(&mut e, &[fallen]);
    assert!(
        !lk::may_block(&offer, defender, fallen),
        "Cleric cannot block Fallen Cleric"
    );
    assert!(
        lk::may_block(&offer, bears, fallen),
        "non-Cleric creature can block Fallen Cleric"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[defender]);
    lk::block(&mut e, &[(fallen, defender)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, daunting_defender()).is_some());
    assert_eq!(lk::zone_of(&e, fallen), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, fallen), 0);
}

#[test]
fn fallen_cleric_morph_turns_face_up() {
    let mut e = lk::game(SEED, &[], &[], &[fallen_cleric()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, fallen_cleric());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let fallen = lk::obj(&e, lk::P0, fallen_cleric());
    assert!(
        e.state()
            .object(fallen)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, fallen), (2, 2));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 4)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: fallen,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();

    assert!(
        !e.state()
            .object(fallen)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, fallen), (4, 2));
}
