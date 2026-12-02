#[allow(clippy::wildcard_imports)]
use super::*;

fn chimeric_mass() -> CardIndex {
    card_index("98066238-28f8-41e3-903a-d367927f23ca")
}

#[test]
fn chimeric_mass_enters_with_x_counters_and_animates_with_charge_pt() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .hand(0, &[chimeric_mass()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let forests = all_on_battlefield(&engine, p0, forest());
    for land in &forests[..3] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, chimeric_mass());
    assert!(matches!(engine.pending(), Pending::ChooseNumber { .. }));
    engine.apply(p0, PlayerAction::ChooseNumber(3)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let mass = on_battlefield(&engine, p0, chimeric_mass()).unwrap();
    assert_eq!(counters_on(&engine, mass, CounterKind::Charge), 3);
    assert!(!types(&engine, mass).contains(TypeSet::CREATURE));

    // Wait a turn cycle so it has no summoning sickness, then animate for {1} and attack for 3.
    assert!(walk_to_own_main(&mut engine, p0));
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: forests[0] })
        .unwrap();
    activate(&mut engine, p0, chimeric_mass(), 0);
    pass_until(&mut engine, stack_is_empty);

    let anim_types = types(&engine, mass);
    assert!(anim_types.contains(TypeSet::ARTIFACT));
    assert!(anim_types.contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, mass), (3, 3));

    let _ = attack_and_collect_blocks(&mut engine, mass, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 17);

    // At opponent's turn, animation expires back to a noncreature artifact.
    reach_their_main_phase(&mut engine, p1);
    assert!(!types(&engine, mass).contains(TypeSet::CREATURE));
}

#[test]
fn chimeric_mass_animated_at_zero_counters_dies_immediately() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest()])
        .hand(0, &[chimeric_mass()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, chimeric_mass());
    assert!(matches!(engine.pending(), Pending::ChooseNumber { .. }));
    engine.apply(p0, PlayerAction::ChooseNumber(0)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, chimeric_mass(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, chimeric_mass()).is_some());
}
