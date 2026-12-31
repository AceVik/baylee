#[allow(clippy::wildcard_imports)]
use super::*;

fn infiltrator_il_kor() -> CardIndex {
    card_index("dd491ac7-3c6c-4a47-94af-071d1edc5eb2")
}

#[test]
fn infiltrator_il_kor_suspends_two_turns_then_attacks_with_haste_and_shadow() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[island(), island()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[infiltrator_il_kor()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let card = in_hand(&engine, p0, infiltrator_il_kor()).expect("Infiltrator in hand");
    tap_all_mana(&mut engine, p0);
    assert!(priority_offer(&engine).suspendable.contains(&card));
    engine
        .apply(p0, PlayerAction::Suspend { card })
        .expect("Suspend 2-{1}{U}");
    assert_eq!(engine.state().object(card).unwrap().zone, Zone::Exile);
    assert_eq!(counters_on(&engine, card, CounterKind::Time), 2);

    accept_free_cast(&mut engine, p0);
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 5
            && on_battlefield(e, p0, infiltrator_il_kor()).is_some()
            && stack_is_empty(e)
    });

    let infiltrator =
        on_battlefield(&engine, p0, infiltrator_il_kor()).expect("Infiltrator cast off Suspend");
    assert!(keywords(&engine, infiltrator).contains(KeywordSet::HASTE));
    assert!(keywords(&engine, infiltrator).contains(KeywordSet::SHADOW));

    let blockers = attack_and_collect_blocks(&mut engine, infiltrator, p1);
    assert!(blockers.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });
    assert_eq!(engine.state().players[1].life, 17);
}
