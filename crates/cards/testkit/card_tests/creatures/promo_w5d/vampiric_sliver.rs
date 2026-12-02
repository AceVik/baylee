#[allow(clippy::wildcard_imports)]
use super::*;

fn vampiric_sliver() -> CardIndex {
    card_index("448037c0-20b5-4ca4-9d8f-2702b4697127")
}

fn sidewinder_sliver() -> CardIndex {
    card_index("de8ccd32-f537-4a11-8dc4-e48836a0b139")
}

#[test]
fn vampiric_sliver_gives_slivers_p1p1_counters_when_damaged_creatures_die() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[vampiric_sliver(), sidewinder_sliver()])
        .battlefield(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vamp = on_battlefield(&engine, p0, vampiric_sliver()).expect("Vampiric Sliver out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");

    let blockers = attack_and_collect_blocks(&mut engine, vamp, p1);
    assert!(blockers.iter().any(|b| b.blocker == bear));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bear, vamp)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert_eq!(counters_on(&engine, vamp, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, vamp), (4, 4));
}
