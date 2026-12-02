#[allow(clippy::wildcard_imports)]
use super::*;

fn kjeldoran_gargoyle() -> CardIndex {
    card_index("b82d1104-8a54-4745-ba8b-eeddcb657338")
}

#[test]
fn kjeldoran_gargoyle_flies_strikes_first_and_gains_life_on_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[kjeldoran_gargoyle()])
        .battlefield(1, &[grizzly_bears(), wind_drake()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gargoyle =
        on_battlefield(&engine, p0, kjeldoran_gargoyle()).expect("Kjeldoran Gargoyle out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    let drake = on_battlefield(&engine, p1, wind_drake()).expect("Wind Drake out");
    assert!(keywords(&engine, gargoyle).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, gargoyle).contains(KeywordSet::FIRST_STRIKE));

    let blockers = attack_and_collect_blocks(&mut engine, gargoyle, p1);
    assert!(!blockers.iter().any(|b| b.blocker == bear));
    assert!(blockers.iter().any(|b| b.blocker == drake));

    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(drake, gargoyle)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(on_battlefield(&engine, p0, kjeldoran_gargoyle()).is_some());
    assert!(in_graveyard(&engine, p1, wind_drake()).is_some());
    assert_eq!(engine.state().players[0].life, 23);
}
