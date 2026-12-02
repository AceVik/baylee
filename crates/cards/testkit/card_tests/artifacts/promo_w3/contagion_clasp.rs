#[allow(clippy::wildcard_imports)]
use super::*;

fn contagion_clasp() -> CardIndex {
    card_index("43f2d81e-aa01-4fa9-9046-6a27a05dbd2d")
}

#[test]
fn contagion_clasp_etb_puts_minus_counter_and_proliferates_twice_down() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), forest(), forest()],
        )
        .hand(0, &[contagion_clasp()])
        .battlefield(1, &[gray_ogre(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let forests = all_on_battlefield(&engine, p0, forest());

    for land in &forests[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, contagion_clasp());
    let _ = pass_until_targets(&mut engine, p0);
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, ogre, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, ogre), (1, 1));
    assert_eq!(counters_on(&engine, elves, CounterKind::M1M1), 0);

    // Proliferate gives Gray Ogre a second -1/-1 counter, killing it cleanly.
    for land in &forests[2..6] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, contagion_clasp(), 1);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Proliferate,
                ..
            }
        )
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ogre],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
}
