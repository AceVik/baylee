//! Behavioral tests for Hateflayer.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hateflayer() -> CardIndex {
    card_index("681d07e6-234f-4544-a2ea-bfbefe6b0b36")
}

#[test]
fn hateflayer_untap_ability_deals_power_wither_damage_when_tapped() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[hateflayer(), mountain(), forest(), forest()])
        .battlefield(1, &[earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let flayer = on_battlefield(&engine, p0, hateflayer()).expect("hateflayer on board");
    let elemental = on_battlefield(&engine, p1, earth_elemental()).expect("elemental on board");
    tap_all_mana(&mut engine, p0);
    // Untapped Hateflayer cannot activate {Q}.
    assert!(!ability_offered(&engine, flayer, 0));

    // Attack unblocked to tap Hateflayer.
    let _ = attack_and_collect_blocks(&mut engine, flayer, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, 15);
    assert!(is_tapped(&engine, flayer));

    tap_all_mana(&mut engine, p0);
    assert!(ability_offered(&engine, flayer, 0));
    activate(&mut engine, p0, hateflayer(), 0);
    aim_at(&mut engine, p0, elemental);
    // {Q} untap cost paid immediately.
    assert!(!is_tapped(&engine, flayer));

    pass_until(&mut engine, stack_is_empty);
    // 5 damage with Wither puts 5 -1/-1 counters on 4/5 Earth Elemental, killing it.
    assert!(on_battlefield(&engine, p1, earth_elemental()).is_none());
    assert!(in_graveyard(&engine, p1, earth_elemental()).is_some());
}
