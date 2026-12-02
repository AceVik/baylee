//! `cards/creatures/promo_w2a/haunted_cadaver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn haunted_cadaver() -> CardIndex {
    card_index("7f46839f-175d-4292-8057-c3e0da206075")
}

/// Haunted Cadaver ({3}{B} 2/2 Zombie):
/// "Whenever this creature deals combat damage to a player, you may sacrifice
/// it. If you do, that player discards three cards."
/// "Morph {1}{B}"
#[test]
fn haunted_cadaver_sacrifices_on_combat_damage_to_discard_three() {
    let mut e = lk::game(
        SEED,
        &[haunted_cadaver()],
        &[],
        &[],
        &[forest(), island(), plains(), swamp()],
    );
    let cadaver = lk::obj(&e, lk::P0, haunted_cadaver());

    let _ = lk::attack(&mut e, &[cadaver]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![cadaver],
        },
    )
    .unwrap();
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
        unreachable!()
    };
    assert_eq!((player, min, max), (lk::P1, 3, 3));
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: options[..3].to_vec(),
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 18);
    assert_eq!(lk::zone_of(&e, cadaver), Zone::Graveyard);
    assert_eq!(hand_size(&e, lk::P1), 1, "damaged player discarded three");
}

#[test]
fn haunted_cadaver_morph_turns_face_up_and_may_decline_sacrifice() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[haunted_cadaver()],
        &[forest(), island(), plains()],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, lk::P0, haunted_cadaver());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let cadaver = lk::obj(&e, lk::P0, haunted_cadaver());
    assert!(
        e.state()
            .object(cadaver)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, cadaver), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: cadaver,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {1}{B} turns face up");
    assert!(
        !e.state()
            .object(cadaver)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    // Advance to P0's next turn, attack, and decline the optional sacrifice.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let opp_hand_before = hand_size(&e, lk::P1);
    let _ = lk::attack(&mut e, &[cadaver]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, cadaver), Zone::Battlefield);
    assert_eq!(hand_size(&e, lk::P1), opp_hand_before);
}
