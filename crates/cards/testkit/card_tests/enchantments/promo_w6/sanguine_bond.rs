//! Tests for `Sanguine Bond` (`73089a39-a2f6-4aa2-a058-e6551475153d`).
use super::*;

fn sanguine_bond() -> CardIndex {
    card_index("73089a39-a2f6-4aa2-a058-e6551475153d")
}

#[test]
fn sanguine_bond_drains_target_opponent_when_you_gain_life() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(642, swamp())
        .battlefield(0, &[sanguine_bond(), plains(), plains()])
        .hand(0, &[soothing_balm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, soothing_balm());
    w6_aim_player(&mut engine, p0, p0);
    w6_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 25);
    assert_eq!(life_of(&engine, p1), 15);
}
