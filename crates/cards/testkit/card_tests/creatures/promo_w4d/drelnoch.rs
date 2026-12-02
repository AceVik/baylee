#[allow(clippy::wildcard_imports)]
use super::*;

fn drelnoch() -> CardIndex {
    card_index("c25465a9-a0f3-48be-8bdf-4aa861da7d3e")
}

#[test]
fn drelnoch_draws_two_once_when_blocked_by_multiple_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[drelnoch()])
        .battlefield(1, &[grizzly_bears(), savannah_lions()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let drel = on_battlefield(&engine, p0, drelnoch()).expect("Drelnoch out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    let lions = on_battlefield(&engine, p1, savannah_lions()).expect("Lions out");
    assert_eq!(hand_size(&engine, p0), 0);

    let blockers = attack_and_collect_blocks(&mut engine, drel, p1);
    assert_eq!(blockers.len(), 2);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bear, drel), (lions, drel)],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(hand_size(&engine, p0), 2);
}
