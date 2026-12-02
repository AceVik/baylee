#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::MIND_UNBOUND;

#[test]
fn mind_unbound_adds_lore_counter_and_draws_equal_to_lore_counters_on_upkeep() {
    let (p0, _p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[MIND_UNBOUND])
        .start();
    keep_mulligans(&mut engine);
    let start_hand = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    reach_main_phase(&mut engine, p0);

    let mu = on_battlefield(&engine, p0, MIND_UNBOUND).unwrap();
    assert_eq!(
        engine
            .state()
            .object(mu)
            .unwrap()
            .counters
            .get(CounterKind::Lore),
        1
    );
    // Upkeep drew 1 card (turn 1 skips normal draw step for starting player).
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        start_hand + 1
    );
}
