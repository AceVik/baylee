//! Tests for `Mighty Emergence` (`e7f038af-977a-42ff-bebb-718b7490188a`).
use super::*;

fn mighty_emergence() -> CardIndex {
    card_index("e7f038af-977a-42ff-bebb-718b7490188a")
}

#[test]
fn mighty_emergence_counters_only_your_creatures_with_power_five_or_more() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(535, forest())
        .battlefield(
            0,
            &[
                mighty_emergence(),
                forest(),
                forest(),
                forest(),
                forest(),
                sol_ring(),
                sol_ring(),
            ],
        )
        .battlefield(1, &[forest(), forest(), forest(), forest(), sol_ring()])
        .hand(0, &[grizzly_bears(), moss_kami()])
        .hand(1, &[moss_kami()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Small creature gets no counters.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    assert_eq!(counters_on(&engine, bears, CounterKind::P1P1), 0);

    // 5/5 enters -> +2/+2 counters -> 7/7.
    cast_with_floating(&mut engine, p0, moss_kami());
    w5_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);
    let kami = on_battlefield(&engine, p0, moss_kami()).unwrap();
    assert_eq!(counters_on(&engine, kami, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, kami), (7, 7));

    // Opponent's 5/5 never triggers your Mighty Emergence.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, moss_kami());
    pass_until(&mut engine, stack_is_empty);
    let opp_kami = on_battlefield(&engine, p1, moss_kami()).unwrap();
    assert_eq!(counters_on(&engine, opp_kami, CounterKind::P1P1), 0);
}
