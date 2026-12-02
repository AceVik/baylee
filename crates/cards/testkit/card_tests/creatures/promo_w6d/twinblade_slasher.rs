//! Behavioral tests for Twinblade Slasher.

#[allow(clippy::wildcard_imports)]
use super::*;

fn twinblade_slasher() -> CardIndex {
    card_index("2375a9c6-28ef-4c8f-909c-0aa7e5fc085c")
}

#[test]
fn twinblade_slasher_activates_once_per_turn_and_deals_wither_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[twinblade_slasher(), forest(), forest(), forest(), forest()],
        )
        .battlefield(1, &[earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let slasher = on_battlefield(&engine, p0, twinblade_slasher()).expect("slasher on board");
    assert!(keywords(&engine, slasher).contains(KeywordSet::WITHER));
    assert_eq!(pt(&engine, slasher), (1, 1));

    let fsts = all_on_battlefield(&engine, p0, forest());
    for &land in &fsts[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    activate(&mut engine, p0, twinblade_slasher(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, slasher), (3, 3));

    // Still has two untapped Forests, but per-turn limit blocks second activation.
    for &land in &fsts[2..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    assert!(!ability_offered(&engine, slasher, 0));

    // Pumped 3/3 deals 3 Wither damage (-1/-1 counters) to blocking Earth Elemental.
    let _ = attack_and_collect_blocks(&mut engine, slasher, p1);
    let elem = on_battlefield(&engine, p1, earth_elemental()).expect("elemental on board");
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elem, slasher)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert_eq!(counters_on(&engine, elem, CounterKind::M1M1), 3);
    assert_eq!(pt(&engine, elem), (1, 2));
}
