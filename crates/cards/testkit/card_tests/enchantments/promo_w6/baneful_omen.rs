//! Tests for `Baneful Omen` (`dc1711cf-c62b-436b-ba35-56bef8ef14d0`).
use super::*;

fn baneful_omen() -> CardIndex {
    card_index("dc1711cf-c62b-436b-ba35-56bef8ef14d0")
}

#[test]
fn baneful_omen_reveals_top_and_drains_opponent_equal_to_mana_value() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(601, swamp())
        .battlefield(0, &[baneful_omen()])
        .hand(0, &[moss_kami()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let top = hand_to_library_top(&mut engine, p0, moss_kami());
    w6_answer_may(&mut engine, p0, true);
    w6_advance_to_turn_main(&mut engine, 2, p1);

    assert_eq!(life_of(&engine, p1), 14);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).last(),
        Some(&top)
    );
}
