#[allow(clippy::wildcard_imports)]
use super::*;

fn viscerid_deepwalker() -> CardIndex {
    card_index("9dea848b-d758-46d0-829d-b096061fd460")
}

#[test]
fn viscerid_deepwalker_suspends_four_turns_then_pumps_and_attacks() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island()])
        .hand(0, &[viscerid_deepwalker()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let card = in_hand(&engine, p0, viscerid_deepwalker()).expect("Deepwalker in hand");
    tap_all_mana(&mut engine, p0);
    assert!(priority_offer(&engine).suspendable.contains(&card));
    engine.apply(p0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(counters_on(&engine, card, CounterKind::Time), 4);

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 9
            && on_battlefield(e, p0, viscerid_deepwalker()).is_some()
            && stack_is_empty(e)
    });

    let walker = on_battlefield(&engine, p0, viscerid_deepwalker()).expect("Deepwalker entered");
    assert!(keywords(&engine, walker).contains(KeywordSet::HASTE));
    assert_eq!(pt(&engine, walker), (2, 3));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, viscerid_deepwalker(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, walker), (3, 3));

    let blockers = attack_and_collect_blocks(&mut engine, walker, p1);
    assert!(blockers.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });
    assert_eq!(engine.state().players[1].life, 17);
}
