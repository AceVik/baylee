//! Tests for `Memory Erosion` (`f4a96881-586d-44ad-b427-5cdf8988f9a1`).
use super::*;

fn memory_erosion() -> CardIndex {
    card_index("f4a96881-586d-44ad-b427-5cdf8988f9a1")
}

#[test]
fn memory_erosion_mills_opponent_only_when_opponent_casts() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(534, island())
        .battlefield(0, &[memory_erosion(), mountain()])
        .battlefield(1, &[forest(), forest()])
        .hand(0, &[shock()])
        .hand(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, shock());
    w5_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        1
    );

    reach_their_main_phase(&mut engine, p1);
    let p1_lib = library_size(&engine, p1);
    cast_from_hand(&mut engine, p1, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p1), p1_lib - 2);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        2
    );
}
