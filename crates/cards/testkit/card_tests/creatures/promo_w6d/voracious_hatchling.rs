//! Behavioral tests for Voracious Hatchling.

#[allow(clippy::wildcard_imports)]
use super::*;

fn voracious_hatchling() -> CardIndex {
    card_index("eab5eb29-bed6-456b-8929-5b9b820aa5a3")
}

#[test]
fn voracious_hatchling_enters_with_counters_lifelinks_and_sheds_on_wb_spells() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[plains(), plains(), plains(), plains(), swamp(), mountain()],
        )
        .hand(
            0,
            &[
                voracious_hatchling(),
                silence(),
                dark_ritual(),
                lightning_bolt(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    for land in all_on_battlefield(&engine, p0, plains()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, voracious_hatchling());
    pass_until(&mut engine, stack_is_empty);

    let hatch = on_battlefield(&engine, p0, voracious_hatchling()).expect("hatchling on board");
    assert!(keywords(&engine, hatch).contains(KeywordSet::LIFELINK));
    assert_eq!(counters_on(&engine, hatch, CounterKind::M1M1), 4);
    assert_eq!(pt(&engine, hatch), (2, 2));

    // Red Lightning Bolt does not remove a counter.
    let mtn = on_battlefield(&engine, p0, mountain()).expect("mountain on board");
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, hatch, CounterKind::M1M1), 4);

    // Next turn: cast black Dark Ritual (4 -> 3) and white Silence (3 -> 2), then attack.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3
            && e.state().turn.phase == Phase::FirstMain
            && e.state().turn.active == p0
            && matches!(e.pending(), Pending::Priority { .. })
    });
    let swp = on_battlefield(&engine, p0, swamp()).expect("swamp on board");
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: swp })
        .unwrap();
    cast_with_floating(&mut engine, p0, dark_ritual());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, hatch, CounterKind::M1M1), 3);

    let pln = all_on_battlefield(&engine, p0, plains())[0];
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: pln })
        .unwrap();
    cast_with_floating(&mut engine, p0, silence());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, hatch, CounterKind::M1M1), 2);
    assert_eq!(pt(&engine, hatch), (4, 4));

    let _ = attack_and_collect_blocks(&mut engine, hatch, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[0].life, 24);
    assert_eq!(engine.state().players[1].life, 13);
}
