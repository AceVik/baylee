//! Tests for `Dark Tutelage` (`0c6ce7c9-316b-4171-a8fa-ca26af1eecb7`).
use super::*;

fn dark_tutelage() -> CardIndex {
    card_index("0c6ce7c9-316b-4171-a8fa-ca26af1eecb7")
}

#[test]
fn dark_tutelage_reveals_puts_into_hand_and_loses_mana_value_life() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(610, swamp())
        .battlefield(0, &[dark_tutelage()])
        .hand(0, &[moss_kami()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let top = hand_to_library_top(&mut engine, p0, moss_kami());
    let hand_after_stack = w6_hand_count(&engine, p0);

    w6_advance_to_turn_main(&mut engine, 3, p0);
    // Revealed Moss Kami (MV 6) moved to hand (+1) plus draw step (+1) = +2.
    assert_eq!(life_of(&engine, p0), 14);
    assert_eq!(w6_hand_count(&engine, p0), hand_after_stack + 2);
    assert!(in_hand(&engine, p0, moss_kami()).is_some_and(|id| id == top));
}
