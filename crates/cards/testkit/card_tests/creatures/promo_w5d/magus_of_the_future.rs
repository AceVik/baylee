#[allow(clippy::wildcard_imports)]
use super::*;

fn magus_of_the_future() -> CardIndex {
    card_index("10758aa7-0f64-499f-8010-514e8fc31b7e")
}

#[test]
fn magus_of_the_future_plays_land_and_casts_creature_from_library_top() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[magus_of_the_future(), island(), island()])
        .hand(0, &[plains(), wind_drake()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let top_drake = hand_to_library_top(&mut engine, p0, wind_drake());
    let top_plains = hand_to_library_top(&mut engine, p0, plains());

    assert!(priority_offer(&engine).lands.contains(&top_plains));
    engine
        .apply(p0, PlayerAction::PlayLand { card: top_plains })
        .unwrap();
    assert!(on_battlefield(&engine, p0, plains()).is_some());

    tap_all_mana(&mut engine, p0);
    assert!(priority_offer(&engine).castable.contains(&top_drake));
    engine
        .apply(p0, PlayerAction::CastSpell { card: top_drake })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, wind_drake()).is_some());
}
