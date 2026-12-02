//! `crates/cards/sets/2018/src/dom/teferi_timebender.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("761bb894-d3f9-4248-af76-1559c502e342")
}

#[test]
fn teferi_timebender_all_three_abilities() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[sol_ring()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p0, sol_ring()).expect("ring");
    engine.dev_state_mut(p0).unwrap().set_tapped(ring, true);

    float_mana(&mut engine, p0, ManaColor::White, 4);
    float_mana(&mut engine, p0, ManaColor::Blue, 2);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let teferi = on_battlefield(&engine, p0, card()).expect("Teferi enters");

    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[ring]);
    pass_until(&mut engine, stack_is_empty);
    assert!(!is_tapped(&engine, ring));

    cross_into_the_next_own_main(&mut engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 2
    );

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, teferi, 5);
    let turn_before = engine.state().turn.number;
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);

    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(engine.state().turn.number, turn_before + 1);
}
