//! `cards/creatures/lgn/shaleskin_plower.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn shaleskin_plower() -> CardIndex {
    card_index("859502df-127f-4577-88c0-923119d37b9d")
}

/// Shaleskin Plower ({3}{R} 3/2 Beast):
/// "Morph {4}{R}"
/// "When this creature is turned face up, destroy target land."
#[test]
fn shaleskin_plower_morph_destroys_target_land_when_turned_face_up() {
    let mut e = lk::game(
        SEED,
        &[],
        &[island()],
        &[shaleskin_plower()],
        &[],
    );
    let p1_island = lk::obj(&e, lk::P1, island());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, shaleskin_plower());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let plower = lk::obj(&e, lk::P0, shaleskin_plower());
    assert_eq!(pt(&e, plower), (2, 2));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 4)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: plower,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::aim(&mut e, &[p1_island], &[]);
    lk::settle(&mut e);

    assert_eq!(pt(&e, plower), (3, 2));
    assert!(in_graveyard(&e, lk::P1, island()).is_some());
}
