#[allow(clippy::wildcard_imports)]
use super::*;

fn boreal_griffin() -> CardIndex {
    card_index("862ecb4e-7030-48d5-bbdf-655662059430")
}

fn snow_covered_plains() -> CardIndex {
    card_index("ac8cc74d-e43b-4118-bba0-dfa8b9c04d45")
}

#[test]
fn boreal_griffin_requires_snow_mana_and_wins_combat_with_first_strike() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut no_snow = Duel::new(SEED, plains())
        .battlefield(0, &[boreal_griffin(), plains()])
        .start();
    keep_mulligans(&mut no_snow);
    reach_main_phase(&mut no_snow, p0);

    let no_snow_griffin =
        on_battlefield(&no_snow, p0, boreal_griffin()).expect("Boreal Griffin out");
    tap_all_mana(&mut no_snow, p0);
    let Pending::Priority { legal, .. } = no_snow.pending().clone() else {
        panic!("expected priority");
    };
    assert!(
        !legal
            .abilities
            .iter()
            .any(|(id, idx)| *id == no_snow_griffin && *idx == 0),
        "non-snow Plains must not pay {{S}}"
    );

    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[boreal_griffin(), snow_covered_plains()])
        .battlefield(1, &[wind_drake()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let griffin = on_battlefield(&engine, p0, boreal_griffin()).expect("Griffin out");
    let drake = on_battlefield(&engine, p1, wind_drake()).expect("Wind Drake out");
    assert!(keywords(&engine, griffin).contains(KeywordSet::FLYING));
    assert!(!keywords(&engine, griffin).contains(KeywordSet::FIRST_STRIKE));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, boreal_griffin(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, griffin).contains(KeywordSet::FIRST_STRIKE));

    let blockers = attack_and_collect_blocks(&mut engine, griffin, p1);
    assert!(blockers.iter().any(|b| b.blocker == drake));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(drake, griffin)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(on_battlefield(&engine, p0, boreal_griffin()).is_some());
    assert!(in_graveyard(&engine, p1, wind_drake()).is_some());
}
