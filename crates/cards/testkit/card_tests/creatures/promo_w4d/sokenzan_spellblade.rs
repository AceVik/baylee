#[allow(clippy::wildcard_imports)]
use super::*;

fn sokenzan_spellblade() -> CardIndex {
    card_index("26e47cc5-9dc7-4d54-80a6-1eb77587df36")
}

#[test]
fn sokenzan_spellblade_pumps_by_hand_size_and_triggers_bushido() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[sokenzan_spellblade(), mountain(), mountain()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[plains(), plains(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let blade = on_battlefield(&engine, p0, sokenzan_spellblade()).expect("Spellblade out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    assert_eq!(pt(&engine, blade), (2, 3));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, sokenzan_spellblade(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, blade), (5, 3));

    let blockers = attack_and_collect_blocks(&mut engine, blade, p1);
    assert!(blockers.iter().any(|b| b.blocker == bear));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bear, blade)],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, blade), (6, 4));
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });
    assert!(on_battlefield(&engine, p0, sokenzan_spellblade()).is_some());
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
}
