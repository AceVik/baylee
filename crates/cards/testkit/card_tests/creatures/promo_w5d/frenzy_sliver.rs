#[allow(clippy::wildcard_imports)]
use super::*;

fn frenzy_sliver() -> CardIndex {
    card_index("d512d4ae-5db3-4fe5-8017-6a942004712d")
}

#[test]
fn frenzy_sliver_pumps_unblocked_sliver_before_combat_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[frenzy_sliver()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sliver = on_battlefield(&engine, p0, frenzy_sliver()).expect("Frenzy Sliver out");
    assert_eq!(pt(&engine, sliver), (1, 1));

    let blockers = attack_and_collect_blocks(&mut engine, sliver, p1);
    assert!(blockers.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert_eq!(pt(&engine, sliver), (2, 1));
    assert_eq!(engine.state().players[1].life, 18);

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, sliver), (1, 1));
}
