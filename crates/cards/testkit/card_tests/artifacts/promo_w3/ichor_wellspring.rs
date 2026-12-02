#[allow(clippy::wildcard_imports)]
use super::*;

fn ichor_wellspring() -> CardIndex {
    card_index("5b5ef43b-13fd-4461-8d2d-18be65e9a790")
}

#[test]
fn ichor_wellspring_draws_on_etb_and_when_put_into_graveyard() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), plains()])
        .hand(0, &[ichor_wellspring(), disenchant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hand_before_cast = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    let lands = all_on_battlefield(&engine, p0, plains());
    for land in &lands[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, ichor_wellspring());
    pass_until(&mut engine, stack_is_empty);

    // Spent 1 card from hand, drew 1 on ETB -> net hand size unchanged.
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_cast
    );

    let wellspring = on_battlefield(&engine, p0, ichor_wellspring()).unwrap();
    for land in &lands[2..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, disenchant());
    let _ = aim_at(&mut engine, p0, wellspring);
    pass_until(&mut engine, stack_is_empty);

    // Spent Disenchant (-1), drew 1 from Wellspring death trigger (+1) -> net hand size unchanged.
    assert!(in_graveyard(&engine, p0, ichor_wellspring()).is_some());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_cast
    );
}
