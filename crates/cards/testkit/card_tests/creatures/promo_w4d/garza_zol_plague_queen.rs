#[allow(clippy::wildcard_imports)]
use super::*;

fn garza_zol_plague_queen() -> CardIndex {
    card_index("5b48e926-fc0e-403c-a47b-1f1d96e2eaf7")
}

#[test]
fn garza_zol_has_haste_flying_and_draws_on_combat_damage_to_player() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                island(),
                swamp(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[garza_zol_plague_queen()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, garza_zol_plague_queen());
    pass_until(&mut engine, stack_is_empty);

    let garza = on_battlefield(&engine, p0, garza_zol_plague_queen()).expect("Garza Zol out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    assert!(keywords(&engine, garza).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, garza).contains(KeywordSet::HASTE));
    assert_eq!(hand_size(&engine, p0), 0);

    let blockers = attack_and_collect_blocks(&mut engine, garza, p1);
    assert!(!blockers.iter().any(|b| b.blocker == bear));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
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
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert_eq!(engine.state().players[1].life, 15);
    assert_eq!(hand_size(&engine, p0), 1);
}

#[test]
fn garza_zol_gains_counter_when_creature_it_damaged_dies() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[garza_zol_plague_queen()])
        .battlefield(1, &[wind_drake()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let garza = on_battlefield(&engine, p0, garza_zol_plague_queen()).expect("Garza Zol out");
    let drake = on_battlefield(&engine, p1, wind_drake()).expect("Wind Drake out");

    let blockers = attack_and_collect_blocks(&mut engine, garza, p1);
    assert!(blockers.iter().any(|b| b.blocker == drake));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(drake, garza)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(in_graveyard(&engine, p1, wind_drake()).is_some());
    assert_eq!(counters_on(&engine, garza, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, garza), (6, 6));
}
