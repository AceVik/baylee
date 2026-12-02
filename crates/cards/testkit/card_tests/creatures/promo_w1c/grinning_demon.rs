//! `cards/creatures/ons/grinning_demon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn grinning_demon() -> CardIndex {
    card_index("3db0207d-d80b-4915-b157-6a3e5b3a154e")
}

/// Grinning Demon ({2}{B}{B} 6/6 Demon):
/// "At the beginning of your upkeep, you lose 2 life."
/// "Morph {2}{B}{B}"
#[test]
fn grinning_demon_loses_two_life_on_controller_upkeep_only() {
    let mut e = lk::game(SEED, &[grinning_demon()], &[], &[], &[]);
    let demon = lk::obj(&e, lk::P0, grinning_demon());
    assert_eq!(pt(&e, demon), (6, 6));

    assert_eq!(
        lk::life(&e, lk::P0),
        18,
        "Turn 1 controller upkeep triggered loss of 2 life"
    );
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(
        lk::life(&e, lk::P0),
        18,
        "opponent upkeep does not trigger Grinning Demon"
    );
    assert_eq!(lk::life(&e, lk::P1), 20);

    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(
        lk::life(&e, lk::P0),
        16,
        "Turn 3 controller upkeep loses another 2 life"
    );
    assert_eq!(lk::life(&e, lk::P1), 20);
}

#[test]
fn grinning_demon_morph_avoids_upkeep_loss_while_face_down() {
    let mut e = lk::game(SEED, &[], &[], &[grinning_demon()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, grinning_demon());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let demon = lk::obj(&e, lk::P0, grinning_demon());
    assert!(
        e.state()
            .object(demon)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, demon), (2, 2));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(lk::life(&e, lk::P0), 20);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: demon,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert!(
        !e.state()
            .object(demon)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, demon), (6, 6));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(lk::life(&e, lk::P0), 18);
}
