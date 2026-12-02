//! Tests for `Relic Putrescence` (`7e6fd429-f925-4ff7-9c6e-34c2c9d15d04`).
use super::*;

fn relic_putrescence() -> CardIndex {
    card_index("7e6fd429-f925-4ff7-9c6e-34c2c9d15d04")
}

#[test]
fn relic_putrescence_poisons_controller_when_enchanted_artifact_taps() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(641, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp()])
        .battlefield(1, &[sol_ring()])
        .hand(0, &[relic_putrescence()])
        .hand(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    w6_cast_aura(&mut engine, p0, relic_putrescence(), ring);

    reach_their_main_phase(&mut engine, p1);
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: ring })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[1].poison, 1);
    assert_eq!(engine.state().players[0].poison, 0);
}
