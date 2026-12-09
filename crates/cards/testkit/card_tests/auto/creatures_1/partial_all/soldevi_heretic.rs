use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::CLOUDSHIFT;

#[test]
fn soldevi_heretic_lets_the_targeted_opponent_draw_after_the_creature_returns() {
    let heretic = card_index("eed353a6-757d-47f6-a118-b951ccf95600");
    let mut engine = lk::game_now(
        SEED,
        &[heretic, grizzly_bears(), plains(), plains(), mountain()],
        &[],
        &[CLOUDSHIFT, lightning_bolt()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let opponent_library = library_size(&engine, lk::P1);
    let own_library = library_size(&engine, lk::P0);

    tap_all_mana(&mut engine, lk::P0);
    activate(&mut engine, lk::P0, heretic, 0);
    aim_at(&mut engine, lk::P0, bears);
    lk::aim(&mut engine, &[], &[lk::P1]);
    cast_with_floating(&mut engine, lk::P0, CLOUDSHIFT);
    aim_at(&mut engine, lk::P0, bears);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == lk::P1),
    );
    lk::yes_no(&mut engine, true);
    lk::settle(&mut engine);
    assert_eq!(library_size(&engine, lk::P0), own_library);
    assert_eq!(library_size(&engine, lk::P1), opponent_library - 1);

    lk::cast_at(&mut engine, lk::P0, lightning_bolt(), &[bears], &[]);
    assert_eq!(in_graveyard(&engine, lk::P0, grizzly_bears()), Some(bears));
}
