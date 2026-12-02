#[allow(clippy::wildcard_imports)]
use super::*;

fn sidewinder_sliver() -> CardIndex {
    card_index("de8ccd32-f537-4a11-8dc4-e48836a0b139")
}

fn frenzy_sliver() -> CardIndex {
    card_index("d512d4ae-5db3-4fe5-8017-6a942004712d")
}

#[test]
fn sidewinder_sliver_grants_flanking_to_all_slivers() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[sidewinder_sliver(), frenzy_sliver()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sidewinder = on_battlefield(&engine, p0, sidewinder_sliver()).expect("Sidewinder out");
    let frenzy = on_battlefield(&engine, p0, frenzy_sliver()).expect("Frenzy Sliver out");
    let elves = on_battlefield(&engine, p1, llanowar_elves()).expect("Elves out");
    assert!(keywords(&engine, sidewinder).contains(KeywordSet::FLANKING));
    assert!(keywords(&engine, frenzy).contains(KeywordSet::FLANKING));

    let blockers = attack_and_collect_blocks(&mut engine, frenzy, p1);
    assert!(blockers.iter().any(|b| b.blocker == elves));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elves, frenzy)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(on_battlefield(&engine, p0, frenzy_sliver()).is_some());
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
}
