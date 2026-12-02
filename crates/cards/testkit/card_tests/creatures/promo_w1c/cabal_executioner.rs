//! `cards/creatures/ons/cabal_executioner.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cabal_executioner() -> CardIndex {
    card_index("b7817579-df4d-41db-bb90-2aabac58f299")
}

/// Cabal Executioner ({2}{B}{B} 2/2 Human Cleric):
/// "Whenever this creature deals combat damage to a player, that player sacrifices a creature."
/// "Morph {3}{B}{B}"
#[test]
fn cabal_executioner_combat_damage_to_player_forces_sacrifice() {
    let mut e = lk::game(
        SEED,
        &[cabal_executioner()],
        &[grizzly_bears(), savannah_lions()],
        &[],
        &[],
    );
    let exec = lk::obj(&e, lk::P0, cabal_executioner());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let lions = lk::obj(&e, lk::P1, savannah_lions());

    let _ = lk::attack(&mut e, &[exec]);
    lk::block(&mut e, &[]);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!("waited for P1 creature sacrifice prompt");
    };
    assert_eq!(player, lk::P1);
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&bears));
    assert!(options.contains(&lions));

    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 18);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::zone_of(&e, lions), Zone::Battlefield);
}

#[test]
fn cabal_executioner_blocked_no_trigger_and_morph_turns_face_up() {
    let mut e = lk::game(
        SEED,
        &[cabal_executioner()],
        &[samite_healer(), grizzly_bears()],
        &[cabal_executioner()],
        &[],
    );
    let exec = lk::obj(&e, lk::P0, cabal_executioner());
    let healer = lk::obj(&e, lk::P1, samite_healer());

    let _ = lk::attack(&mut e, &[exec]);
    lk::block(&mut e, &[(healer, exec)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, samite_healer()).is_some());
    assert!(on_battlefield(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::life(&e, lk::P1), 20);

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, cabal_executioner());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let morphed = in_hand(&e, lk::P0, cabal_executioner());
    assert!(morphed.is_none());
    let face_down = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| id != exec && e.state().object(id).unwrap().controller == lk::P0)
        .unwrap();
    assert!(
        e.state()
            .object(face_down)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 3)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: face_down,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert!(
        !e.state()
            .object(face_down)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, face_down), (2, 2));
}
