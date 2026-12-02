//! `cards/creatures/promo_w3/exiled_doomsayer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn exiled_doomsayer() -> CardIndex {
    card_index("7a4c2d47-3489-4e56-b38b-de2dddd942ad")
}

fn broodhatch_nantuko() -> CardIndex {
    card_index("b0a54050-3493-4ff6-8eca-e43b92c1f3d3")
}

/// Exiled Doomsayer ({1}{W} 1/2 Human Cleric):
/// "All morph costs cost {2} more. (This doesn't affect the cost to cast
/// creature spells face down.)"
#[test]
fn exiled_doomsayer_taxes_morph_turn_face_up_for_both_players_not_face_down_cast() {
    let mut e = lk::game(
        SEED,
        &[exiled_doomsayer()],
        &[],
        &[broodhatch_nantuko()],
        &[broodhatch_nantuko()],
    );
    let doomsayer = lk::obj(&e, lk::P0, exiled_doomsayer());
    assert_eq!(pt(&e, doomsayer), (1, 2));

    // Casting face down still costs {3} (unaffected by Exiled Doomsayer).
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, broodhatch_nantuko());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    let my_morph = lk::obj(&e, lk::P0, broodhatch_nantuko());
    assert!(
        e.state()
            .object(my_morph)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );

    // Printed Morph {2}{G} is not enough; Exiled Doomsayer makes it {4}{G}.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Green, 1)],
    );
    assert!(
        !lk::offered(
            &e,
            broodhatch_nantuko(),
            lk::P0,
            baylee_engine::choice::TURN_FACE_UP
        ),
        "Morph {{2}}{{G}} taxed by {{2}} cannot be paid with {{2}}{{G}}"
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    assert!(lk::offered(
        &e,
        broodhatch_nantuko(),
        lk::P0,
        baylee_engine::choice::TURN_FACE_UP
    ));
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: my_morph,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("total {4}{G} pays taxed morph cost");
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(
        !e.state()
            .object(my_morph)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );

    // Opponent's morph turn-face-up cost is also taxed by {2}.
    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P1, broodhatch_nantuko());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P1, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    assert_eq!(lk::pool_total(&e, lk::P1), 0);

    let opp_morph = lk::obj(&e, lk::P1, broodhatch_nantuko());
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Colorless, 2), (ManaColor::Green, 1)],
    );
    assert!(!lk::offered(
        &e,
        broodhatch_nantuko(),
        lk::P1,
        baylee_engine::choice::TURN_FACE_UP
    ));

    lk::float(&mut e, lk::P1, &[(ManaColor::Colorless, 2)]);
    e.apply(
        lk::P1,
        PlayerAction::ActivateAbility {
            source: opp_morph,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("opponent pays {4}{G} to turn face up");
    assert_eq!(lk::pool_total(&e, lk::P1), 0);
    assert!(
        !e.state()
            .object(opp_morph)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
}
