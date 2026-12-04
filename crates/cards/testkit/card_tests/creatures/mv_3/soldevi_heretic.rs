//! `cards/creatures/mv_3/soldevi_heretic.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn soldevi_heretic() -> CardIndex {
    card_index("eed353a6-757d-47f6-a118-b951ccf95600")
}

#[test]
fn soldevi_heretic_prevents_two_damage_when_the_opponent_declines_the_draw() {
    let mut engine = lk::game(
        SEED,
        &[soldevi_heretic(), grizzly_bears(), plains(), mountain()],
        &[],
        &[lightning_bolt()],
        &[],
    );
    let heretic = lk::obj(&engine, lk::P0, soldevi_heretic());
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let opponent_library = library_size(&engine, lk::P1);

    tap_all_mana(&mut engine, lk::P0);
    activate(&mut engine, lk::P0, soldevi_heretic(), 0);
    aim_at(&mut engine, lk::P0, bears);
    assert!(
        engine
            .apply(
                lk::P0,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![lk::P0],
                },
            )
            .is_err(),
        "the controller cannot choose themselves as the opponent"
    );
    lk::aim(&mut engine, &[], &[lk::P1]);
    assert!(is_tapped(&engine, heretic));
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == lk::P1),
    );
    lk::yes_no(&mut engine, false);
    lk::settle(&mut engine);
    assert_eq!(library_size(&engine, lk::P1), opponent_library);

    lk::cast_at(&mut engine, lk::P0, lightning_bolt(), &[bears], &[]);
    assert_eq!(lk::damage_on(&engine, bears), 1);
    assert_eq!(
        on_battlefield(&engine, lk::P0, grizzly_bears()),
        Some(bears)
    );
}
