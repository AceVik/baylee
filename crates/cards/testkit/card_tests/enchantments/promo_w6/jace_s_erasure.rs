//! Tests for `Jace's Erasure` (`bb7c069b-8d3f-4ba2-874b-8ec575fd6dd4`).
use super::*;

fn jace_s_erasure() -> CardIndex {
    card_index("bb7c069b-8d3f-4ba2-874b-8ec575fd6dd4")
}

#[test]
fn jace_s_erasure_mills_target_player_on_each_draw() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(623, island())
        .battlefield(0, &[jace_s_erasure()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_lib = library_size(&engine, p1);
    w6_aim_player(&mut engine, p0, p1);
    w6_answer_may(&mut engine, p0, true);
    w6_advance_to_turn_main(&mut engine, 3, p0);

    // P1 drew 1 on Turn 2, then milled 1 on P0's Turn 3 draw step.
    assert_eq!(library_size(&engine, p1), p1_lib - 2);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        1
    );
}
