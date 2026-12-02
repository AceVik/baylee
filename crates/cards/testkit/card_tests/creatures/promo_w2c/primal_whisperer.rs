//! `cards/creatures/lgn/primal_whisperer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn primal_whisperer() -> CardIndex {
    card_index("dfe51046-12db-4be8-a4b4-ffa6359cac15")
}

fn sootfeather_flock() -> CardIndex {
    card_index("54a4bde3-c61f-44ea-bd2f-cdbf6a76eefa")
}

/// Primal Whisperer ({4}{G} 2/2 Elf Soldier):
/// "This creature gets +2/+2 for each face-down creature on the battlefield."
/// "Morph {3}{G}"
#[test]
fn primal_whisperer_scales_by_two_for_each_face_down_creature_and_has_morph() {
    let mut e = lk::game(
        SEED,
        &[primal_whisperer()],
        &[],
        &[sootfeather_flock(), primal_whisperer()],
        &[sootfeather_flock()],
    );
    let whisperer = lk::obj(&e, lk::P0, primal_whisperer());
    assert_eq!(pt(&e, whisperer), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, sootfeather_flock());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    assert_eq!(pt(&e, whisperer), (4, 4));

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P1, sootfeather_flock());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P1, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    assert_eq!(pt(&e, whisperer), (6, 6));

    reach_their_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, primal_whisperer());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    assert_eq!(pt(&e, whisperer), (8, 8));

    let face_down = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            let obj = e.state().object(id).unwrap();
            obj.controller == lk::P0
                && obj.status.contains(Status::FACE_DOWN)
                && id != lk::obj(&e, lk::P0, sootfeather_flock())
        })
        .unwrap();
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 3)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: face_down,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert_eq!(pt(&e, whisperer), (6, 6));
    assert_eq!(pt(&e, face_down), (6, 6));
}
