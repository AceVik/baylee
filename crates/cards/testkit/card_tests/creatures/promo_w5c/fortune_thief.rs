//! `cards/sets/2006/src/tsp/fortune_thief.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::event::Cause;

fn fortune_thief() -> CardIndex {
    card_index("860add4f-8fe4-4441-b394-f3a48d610b90")
}

#[test]
fn fortune_thief_morphs_and_sets_damage_life_floor_to_one() {
    let mut e = lk::game(
        SEED,
        &[mountain(), mountain(), mountain()],
        &[],
        &[fortune_thief()],
        &[lightning_bolt()],
    );
    cast_from_hand(&mut e, lk::P0, fortune_thief());
    let slot = choose_cast_kind(&e, CastModeKind::Disguise);
    e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    lk::settle(&mut e);
    let thief = lk::obj(&e, lk::P0, fortune_thief());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: thief,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert_eq!(pt(&e, thief), (0, 1));

    // Drop P0 to 2 life, then have P1 cast Lightning Bolt (3 damage) at P0.
    e.dev_state_mut(lk::P0)
        .unwrap()
        .change_life(lk::P0, -18, Cause::Effect);
    assert_eq!(lk::life(&e, lk::P0), 2);

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, lightning_bolt(), &[], &[lk::P0]);
    assert_eq!(lk::life(&e, lk::P0), 1, "damage reduced life to 1 instead");
}
