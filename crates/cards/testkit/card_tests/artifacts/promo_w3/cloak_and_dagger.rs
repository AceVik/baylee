#[allow(clippy::wildcard_imports)]
use super::*;

fn cloak_and_dagger() -> CardIndex {
    card_index("73ca14bb-0586-4716-8d4c-738a93950ed5")
}

fn prickly_boggart() -> CardIndex {
    card_index("fa110e05-6759-4eeb-96eb-9b7a8e4a94c3")
}

#[test]
fn cloak_and_dagger_auto_attaches_to_any_entering_rogue_and_grants_shroud() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[cloak_and_dagger(), swamp()])
        .hand(0, &[prickly_boggart()])
        .battlefield(1, &[mountain(), swamp()])
        .hand(1, &[lightning_bolt(), prickly_boggart()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let cloak = on_battlefield(&engine, p0, cloak_and_dagger()).unwrap();
    let cloak_ty = types(&engine, cloak);
    assert!(cloak_ty.contains(TypeSet::KINDRED));
    assert!(cloak_ty.contains(TypeSet::ARTIFACT));

    // Cast Rogue -> may attach Cloak and Dagger without paying Equip {3}.
    cast_from_hand(&mut engine, p0, prickly_boggart());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let boggart = on_battlefield(&engine, p0, prickly_boggart()).unwrap();
    assert_eq!(pt(&engine, boggart), (3, 1));
    assert!(keywords(&engine, boggart).contains(KeywordSet::SHROUD));

    // Opponent cannot target shrouded Rogue with Lightning Bolt, and P1's entering Rogue can also trigger it.
    reach_their_main_phase(&mut engine, p1);
    let p1_mtn = on_battlefield(&engine, p1, mountain()).unwrap();
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: p1_mtn })
        .unwrap();
    cast_with_floating(&mut engine, p1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets");
    };
    assert!(!options.contains(&boggart));
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    cast_from_hand(&mut engine, p1, prickly_boggart());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let p1_boggart = on_battlefield(&engine, p1, prickly_boggart()).unwrap();
    assert_eq!(pt(&engine, p1_boggart), (3, 1));
    assert_eq!(pt(&engine, boggart), (1, 1));
}
