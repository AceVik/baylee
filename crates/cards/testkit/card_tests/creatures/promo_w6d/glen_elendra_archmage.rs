//! Behavioral tests for Glen Elendra Archmage.

#[allow(clippy::wildcard_imports)]
use super::*;

fn glen_elendra_archmage() -> CardIndex {
    card_index("5f3f68b5-8c6a-4181-bb8a-9c73967d198a")
}

#[test]
fn glen_elendra_archmage_counters_noncreature_and_persists_once() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[glen_elendra_archmage(), island()])
        .battlefield(1, &[forest(), forest(), forest()])
        .hand(1, &[sol_ring(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    reach_their_main_phase(&mut engine, p1);

    // Opponent casts a creature spell: Archmage cannot counter it.
    let mut paid = 0;
    for land in all_on_battlefield(&engine, p1, forest()) {
        if paid < 1 {
            engine
                .apply(p1, PlayerAction::ActivateManaAbility { source: land })
                .unwrap();
            paid += 1;
        }
    }
    cast_with_floating(&mut engine, p1, llanowar_elves());
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let arch = on_battlefield(&engine, p0, glen_elendra_archmage()).expect("archmage on board");
    assert!(!ability_offered(&engine, arch, 0));
    pass_until(&mut engine, stack_is_empty);

    // Opponent casts noncreature Sol Ring: Archmage sacrifices to counter it, then persists.
    let mut paid_ring = 0;
    for land in all_on_battlefield(&engine, p1, forest()) {
        if !is_tapped(&engine, land) && paid_ring < 1 {
            engine
                .apply(p1, PlayerAction::ActivateManaAbility { source: land })
                .unwrap();
            paid_ring += 1;
        }
    }
    cast_with_floating(&mut engine, p1, sol_ring());
    engine.apply(p1, PlayerAction::PassPriority).unwrap();

    let ring = on_stack(&engine, sol_ring()).expect("sol ring on stack");
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, glen_elendra_archmage(), 0);
    aim_at(&mut engine, p0, ring);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());
    assert!(on_battlefield(&engine, p1, sol_ring()).is_none());

    let persisted = on_battlefield(&engine, p0, glen_elendra_archmage()).expect("persisted back");
    assert_eq!(counters_on(&engine, persisted, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, persisted), (1, 1));

    // Dying a second time with a -1/-1 counter keeps it in the graveyard.
    kill(&mut engine, persisted);
    assert!(on_battlefield(&engine, p0, glen_elendra_archmage()).is_none());
    assert!(in_graveyard(&engine, p0, glen_elendra_archmage()).is_some());
}
