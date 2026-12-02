//! `Undying Evil` — `{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn undying_evil() -> CardIndex {
    card_index("3ceaeb1b-8b25-453d-ac09-e466cfdd9c77")
}

/// Oracle: "Target creature gains undying until end of turn."
#[test]
fn undying_evil_returns_creature_with_plus_one_counter_and_not_a_second_time() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .hand(
            0,
            &[
                undying_evil(),
                lightning_bolt(),
                undying_evil(),
                lightning_bolt(),
            ],
        )
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                mountain(),
                mountain(),
                index::GRIZZLY_BEARS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let sw1 = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == p0 && o.card.is_some_and(|c| c.index == swamp()))
        })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: sw1 })
        .unwrap();
    cast_with_floating(&mut engine, p0, undying_evil());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, bears).contains(KeywordSet::UNDYING));

    let m1 = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p0 && o.card.is_some_and(|c| c.index == mountain())
            })
        })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: m1 })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    let returned = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    assert_eq!(
        engine
            .state()
            .object(returned)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );
    assert_eq!(pt(&engine, returned), (3, 3));

    // Granting undying again will NOT return it when it dies with a +1/+1 counter.
    let sw2 = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            id != sw1
                && engine.state().object(id).is_some_and(|o| {
                    o.controller == p0 && o.card.is_some_and(|c| c.index == swamp())
                })
        })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: sw2 })
        .unwrap();
    cast_with_floating(&mut engine, p0, undying_evil());
    aim_at(&mut engine, p0, returned);
    pass_until(&mut engine, stack_is_empty);

    let m2 = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            id != m1
                && engine.state().object(id).is_some_and(|o| {
                    o.controller == p0 && o.card.is_some_and(|c| c.index == mountain())
                })
        })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: m2 })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    aim_at(&mut engine, p0, returned);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, index::GRIZZLY_BEARS).is_none());
    assert!(in_graveyard(&engine, p0, index::GRIZZLY_BEARS).is_some());
}
