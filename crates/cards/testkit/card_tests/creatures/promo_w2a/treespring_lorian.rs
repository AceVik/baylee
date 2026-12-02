//! `cards/creatures/promo_w2a/treespring_lorian.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn treespring_lorian() -> CardIndex {
    card_index("6f3ed8a1-ff5f-411b-9d87-0cce52f42344")
}

/// Treespring Lorian ({5}{G} 5/4 Beast):
/// "Morph {5}{G}"
#[test]
fn treespring_lorian_casts_face_down_and_turns_face_up_as_5_4() {
    let mut e = lk::game(SEED, &[], &[], &[treespring_lorian()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, lk::P0, treespring_lorian());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let lorian = lk::obj(&e, lk::P0, treespring_lorian());
    assert!(
        e.state()
            .object(lorian)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, lorian), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 6)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: lorian,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {5}{G} turns Treespring Lorian face up");
    assert!(
        !e.state()
            .object(lorian)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, lorian), (5, 4));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[lorian]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15, "5/4 deals 5 combat damage");
}
