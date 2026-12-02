//! `crates/cards/sets/2018/src/med/gideon_blackblade.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("813c19f5-3580-488d-9eee-c7a563def532")
}

#[test]
fn gideon_blackblade_static_creature_prevention_plus_and_exile() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_elves()])
        .battlefield(1, &[sol_ring()])
        .hand(0, &[card()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::White, 3);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    let gideon = on_battlefield(&engine, p0, card()).expect("Gideon enters");
    assert!(types(&engine, gideon).contains(TypeSet::CREATURE));
    assert!(types(&engine, gideon).contains(TypeSet::PLANESWALKER));
    assert_eq!(pt(&engine, gideon), (4, 4));
    assert!(keywords(&engine, gideon).contains(KeywordSet::INDESTRUCTIBLE));

    // +1 (index 6) grants choice of vigilance (0), lifelink (1), or indestructible (2).
    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("elf");
    activate(&mut engine, p0, card(), 6);
    target_objects(&mut engine, p0, &[elf]);
    pass_until(&mut engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. })
    });
    engine.apply(p0, PlayerAction::ChooseMode(1)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, elf).contains(KeywordSet::LIFELINK));
    assert_eq!(counters_on(&engine, gideon, CounterKind::Loyalty), 5);

    // Opponent Bolt on p0's turn has its damage prevented.
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    float_mana(&mut engine, p1, ManaColor::Red, 1);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    target_objects(&mut engine, p1, &[gideon]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, gideon, CounterKind::Loyalty), 5);

    // On opponent's turn, Gideon stops being a creature.
    reach_their_main_phase(&mut engine, p1);
    assert!(!types(&engine, gideon).contains(TypeSet::CREATURE));

    // -6 (index 7) exiles target nonland permanent.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, gideon, 1);
    let ring = on_battlefield(&engine, p1, sol_ring()).expect("opp ring");
    activate(&mut engine, p0, card(), 7);
    target_objects(&mut engine, p0, &[ring]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(ring).unwrap().zone, Zone::Exile);
}
