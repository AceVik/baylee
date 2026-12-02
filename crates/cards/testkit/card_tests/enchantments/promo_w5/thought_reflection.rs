//! Tests for `Thought Reflection` (`692a6833-3014-42f6-b1ad-333bb3292c65`).
use super::*;

fn thought_reflection() -> CardIndex {
    card_index("692a6833-3014-42f6-b1ad-333bb3292c65")
}

#[test]
fn thought_reflection_doubles_draws_for_controller_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(554, island())
        .battlefield(0, &[thought_reflection()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_hand_t1 = hand_count(&engine, p0);
    let p1_hand_t1 = hand_count(&engine, p1);
    let p0_lib_t1 = library_size(&engine, p0);

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(hand_count(&engine, p1), p1_hand_t1 + 1);

    w5_advance_to_turn_main(&mut engine, 3, p0);
    assert_eq!(hand_count(&engine, p0), p0_hand_t1 + 2);
    assert_eq!(library_size(&engine, p0), p0_lib_t1 - 2);
}
