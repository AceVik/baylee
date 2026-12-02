#[allow(clippy::wildcard_imports)]
use super::*;

fn knight_of_sursi() -> CardIndex {
    card_index("8dfe5fb5-89f1-42be-9038-40d3c71ce59a")
}

#[test]
fn knight_of_sursi_suspends_then_wins_combat_with_flanking_and_flying() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains()])
        .battlefield(1, &[wind_drake()])
        .hand(0, &[knight_of_sursi()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let card = in_hand(&engine, p0, knight_of_sursi()).expect("Knight in hand");
    tap_all_mana(&mut engine, p0);
    assert!(priority_offer(&engine).suspendable.contains(&card));
    engine
        .apply(p0, PlayerAction::Suspend { card })
        .expect("Suspend 3-{W}");
    assert_eq!(counters_on(&engine, card, CounterKind::Time), 3);

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 7
            && on_battlefield(e, p0, knight_of_sursi()).is_some()
            && stack_is_empty(e)
    });

    let knight = on_battlefield(&engine, p0, knight_of_sursi()).expect("Knight entered");
    let drake = on_battlefield(&engine, p1, wind_drake()).expect("Wind Drake out");
    assert!(keywords(&engine, knight).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, knight).contains(KeywordSet::FLANKING));
    assert!(keywords(&engine, knight).contains(KeywordSet::HASTE));

    let blockers = attack_and_collect_blocks(&mut engine, knight, p1);
    assert!(blockers.iter().any(|b| b.blocker == drake));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(drake, knight)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(on_battlefield(&engine, p0, knight_of_sursi()).is_some());
    assert!(in_graveyard(&engine, p1, wind_drake()).is_some());
}
