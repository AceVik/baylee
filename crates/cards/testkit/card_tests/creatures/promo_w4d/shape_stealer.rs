#[allow(clippy::wildcard_imports)]
use super::*;

fn shape_stealer() -> CardIndex {
    card_index("fa9a6617-fd89-490e-9ca5-8e6da99d89ed")
}

#[test]
fn shape_stealer_copies_pt_when_blocked_and_resets_at_end_of_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[shape_stealer()])
        .battlefield(1, &[glacial_wall()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let stealer = on_battlefield(&engine, p0, shape_stealer()).expect("Shape Stealer out");
    let wall = on_battlefield(&engine, p1, glacial_wall()).expect("Glacial Wall out");
    assert_eq!(pt(&engine, stealer), (1, 1));

    let blockers = attack_and_collect_blocks(&mut engine, stealer, p1);
    assert!(blockers.iter().any(|b| b.blocker == wall));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(wall, stealer)],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, stealer), (0, 7));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, stealer), (1, 1));
}

#[test]
fn shape_stealer_copies_pt_when_blocking_a_larger_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[shape_stealer()])
        .battlefield(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let stealer = on_battlefield(&engine, p0, shape_stealer()).expect("Shape Stealer out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Grizzly Bears out");

    let blockers = attack_and_collect_blocks(&mut engine, bear, p0);
    assert!(blockers.iter().any(|b| b.blocker == stealer));
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(stealer, bear)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(in_graveyard(&engine, p0, shape_stealer()).is_some());
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
}
