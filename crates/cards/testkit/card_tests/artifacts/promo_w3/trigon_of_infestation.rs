#[allow(clippy::wildcard_imports)]
use super::*;

fn trigon_of_infestation() -> CardIndex {
    card_index("6af2b898-7ba0-4641-8234-5171397cf602")
}

#[test]
fn trigon_of_infestation_recharges_with_gg_and_creates_infect_insect_token() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), forest(), forest()],
        )
        .hand(0, &[trigon_of_infestation()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let forests = all_on_battlefield(&engine, p0, forest());
    for land in &forests[..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, trigon_of_infestation());
    pass_until(&mut engine, stack_is_empty);

    let trigon = on_battlefield(&engine, p0, trigon_of_infestation()).unwrap();
    assert_eq!(counters_on(&engine, trigon, CounterKind::Charge), 3);

    // Recharge with {G}{G}, {T} -> 4 charge counters.
    for land in &forests[4..6] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, trigon_of_infestation(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, trigon, CounterKind::Charge), 4);

    // Next turn remove 1 charge counter ({2}, {T}) -> 1/1 green Phyrexian Insect with infect.
    assert!(walk_to_own_main(&mut engine, p0));
    let forests = all_on_battlefield(&engine, p0, forest());
    for land in &forests[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, trigon_of_infestation(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, trigon, CounterKind::Charge), 3);
    let insects = tokens_of(&engine, p0);
    assert_eq!(insects.len(), 1);
    let insect = insects[0];
    assert_eq!(pt(&engine, insect), (1, 1));
    assert!(keywords(&engine, insect).contains(KeywordSet::INFECT));
    assert!(
        engine
            .state()
            .object(insect)
            .unwrap()
            .characteristics()
            .colors
            .contains(baylee_core::color::Color::Green)
    );

    // Following turn: Insect deals 1 poison counter and 0 life loss on unblocked attack.
    assert!(walk_to_own_main(&mut engine, p0));
    let _ = attack_and_collect_blocks(&mut engine, insect, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(engine.state().players[1].poison, 1);
    assert_eq!(legends_kit::life(&engine, p1), 20);
}
