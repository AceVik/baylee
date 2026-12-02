//! `cards/creatures/promo_w2a/riptide_entrancer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn riptide_entrancer() -> CardIndex {
    card_index("d0bf59a2-347c-4c3e-85cf-b27a2af77192")
}

/// Riptide Entrancer ({1}{U}{U} 1/1 Human Wizard):
/// "Whenever this creature deals combat damage to a player, you may sacrifice
/// it. If you do, gain control of target creature that player controls. (This
/// effect lasts indefinitely.)"
/// "Morph {U}{U}"
#[test]
fn riptide_entrancer_sacrifices_to_gain_control_indefinitely() {
    let mut e = lk::game(SEED, &[riptide_entrancer()], &[craw_wurm()], &[], &[]);
    let entrancer = lk::obj(&e, lk::P0, riptide_entrancer());
    let wurm = lk::obj(&e, lk::P1, craw_wurm());

    let _ = lk::attack(&mut e, &[entrancer]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[wurm], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![entrancer],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 19);
    assert_eq!(lk::zone_of(&e, entrancer), Zone::Graveyard);
    assert_eq!(e.state().object(wurm).unwrap().controller, lk::P0);

    // Control lasts indefinitely across turns.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(e.state().object(wurm).unwrap().controller, lk::P0);
}

#[test]
fn riptide_entrancer_morph_turns_face_up_and_may_decline_sacrifice() {
    let mut e = lk::game(SEED, &[], &[grizzly_bears()], &[riptide_entrancer()], &[]);
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, lk::P0, riptide_entrancer());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let entrancer = lk::obj(&e, lk::P0, riptide_entrancer());
    assert!(
        e.state()
            .object(entrancer)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, entrancer), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 2)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: entrancer,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {U}{U} turns face up");
    assert_eq!(pt(&e, entrancer), (1, 1));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[entrancer]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bear], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, entrancer), Zone::Battlefield);
    assert_eq!(e.state().object(bear).unwrap().controller, lk::P1);
}
