//! `cards/creatures/scg/aphetto_runecaster.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn aphetto_runecaster() -> CardIndex {
    card_index("949eb86a-94b2-4c9f-8040-f4ad8e1a7e33")
}

fn wall_of_deceit() -> CardIndex {
    card_index("73714a40-5e8d-4aea-87fe-5aa0db53d6ff")
}

/// Aphetto Runecaster ({3}{U} 2/3 Human Wizard):
/// "Whenever a permanent is turned face up, you may draw a card."
#[test]
fn aphetto_runecaster_may_draw_whenever_permanent_turns_face_up() {
    let mut e = lk::game(
        SEED,
        &[aphetto_runecaster()],
        &[],
        &[wall_of_deceit()],
        &[],
    );
    let hand_before = e.state().zones.list(ZoneLocation::Hand(lk::P0)).len();

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, wall_of_deceit());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    let wall = lk::obj(&e, lk::P0, wall_of_deceit());

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: wall,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        hand_before
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    activate(&mut e, lk::P0, wall_of_deceit(), 0);
    lk::settle(&mut e);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: wall,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        hand_before
    );
}
