//! `cards/creatures/promo_w3/zombie_cutthroat.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn zombie_cutthroat() -> CardIndex {
    card_index("a0b6aa7d-a8cd-4af7-8fb2-d2fa0861e123")
}

/// Zombie Cutthroat ({3}{B}{B} 3/4 Zombie):
/// "Morph—Pay 5 life."
#[test]
fn zombie_cutthroat_turns_face_up_by_paying_five_life() {
    let mut e = lk::game(SEED, &[], &[], &[zombie_cutthroat()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, zombie_cutthroat());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let cutthroat = lk::obj(&e, lk::P0, zombie_cutthroat());
    assert!(
        e.state()
            .object(cutthroat)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, cutthroat), (2, 2));
    assert_eq!(lk::life(&e, lk::P0), 20);

    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: cutthroat,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph—Pay 5 life turns Zombie Cutthroat face up");

    assert_eq!(lk::life(&e, lk::P0), 15, "paid 5 life for morph cost");
    assert!(
        !e.state()
            .object(cutthroat)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, cutthroat), (3, 4));
}
