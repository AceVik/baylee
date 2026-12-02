//! Tests for `Electropotence` (`c2459c41-82b4-4ca2-b634-11b55ddb63d9`).
use super::*;

fn electropotence() -> CardIndex {
    card_index("c2459c41-82b4-4ca2-b634-11b55ddb63d9")
}

#[test]
fn electropotence_pays_to_deal_creature_power_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(617, mountain())
        .battlefield(
            0,
            &[
                electropotence(),
                island(),
                island(),
                island(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[coral_commando()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, coral_commando());
    w6_aim_player(&mut engine, p0, p1);
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 17);
}

#[test]
fn electropotence_can_decline_payment() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(618, mountain())
        .battlefield(0, &[electropotence(), island(), island(), island()])
        .hand(0, &[coral_commando()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, coral_commando());
    w6_aim_player(&mut engine, p0, p1);
    w6_answer_may(&mut engine, p0, false);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 20);
}
