//! Behavioral tests for Sturdy Hatchling.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sturdy_hatchling() -> CardIndex {
    card_index("08e95b6c-9f4c-42d9-ad64-2d905d781d49")
}

#[test]
fn sturdy_hatchling_enters_with_counters_gains_shroud_and_sheds_counters() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island(), island(), forest()])
        .battlefield(1, &[mountain(), llanowar_elves()])
        .hand(0, &[sturdy_hatchling(), unsummon(), giant_growth()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast {3}{G/U} using 4 Islands, keeping Forest free for later.
    for land in all_on_battlefield(&engine, p0, island()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, sturdy_hatchling());
    pass_until(&mut engine, stack_is_empty);

    let hatch = on_battlefield(&engine, p0, sturdy_hatchling()).expect("hatchling on board");
    assert_eq!(counters_on(&engine, hatch, CounterKind::M1M1), 4);
    assert_eq!(pt(&engine, hatch), (2, 2));

    // {G/U} grants Shroud until end of turn; opponent cannot target it with Lightning Bolt.
    let fst = on_battlefield(&engine, p0, forest()).expect("forest on board");
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: fst })
        .unwrap();
    activate(&mut engine, p0, sturdy_hatchling(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, hatch).contains(KeywordSet::SHROUD));

    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Lightning Bolt target choice");
    };
    assert!(!options.contains(&hatch), "shroud prevents targeting");
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Turn 3: Shroud expired; blue spell removes 1 counter and green spell removes another.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3
            && e.state().turn.phase == Phase::FirstMain
            && e.state().turn.active == p0
            && matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(!keywords(&engine, hatch).contains(KeywordSet::SHROUD));

    let opp_elf = on_battlefield(&engine, p1, llanowar_elves()).expect("opp elf on board");
    let isl = all_on_battlefield(&engine, p0, island())[0];
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: isl })
        .unwrap();
    cast_with_floating(&mut engine, p0, unsummon());
    aim_at(&mut engine, p0, opp_elf);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, hatch, CounterKind::M1M1), 3);

    let fst3 = on_battlefield(&engine, p0, forest()).expect("forest on board");
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: fst3 })
        .unwrap();
    cast_with_floating(&mut engine, p0, giant_growth());
    aim_at(&mut engine, p0, hatch);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, hatch, CounterKind::M1M1), 2);
}
