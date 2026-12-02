#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::subtypes;

fn chimeric_coils() -> CardIndex {
    card_index("dd42b9eb-c341-4712-88ee-fce38aace663")
}

#[test]
fn chimeric_coils_animates_as_x_x_construct_and_sacrifices_at_end_step() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                chimeric_coils(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let coils = on_battlefield(&engine, p0, chimeric_coils()).unwrap();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, chimeric_coils(), 0);
    let Pending::ChooseNumber { min, max, .. } = engine.pending().clone() else {
        panic!("expected ChooseNumber for X, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 3));
    engine.apply(p0, PlayerAction::ChooseNumber(3)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, coils), (3, 3));
    let chars = engine.state().object(coils).unwrap().characteristics();
    assert!(
        chars
            .types
            .contains(TypeSet::ARTIFACT.union(TypeSet::CREATURE))
    );
    assert!(chars.subtypes.contains(subtypes::creature::CONSTRUCT));

    let _ = attack_and_collect_blocks(&mut engine, coils, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 17);

    // Still on battlefield during SecondMain; sacrificed at the beginning of the next end step.
    assert!(on_battlefield(&engine, p0, chimeric_coils()).is_some());
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(
        in_graveyard(&engine, p0, chimeric_coils()).is_some(),
        "sacrificed at the beginning of the next end step"
    );
}

#[test]
fn chimeric_coils_with_x_zero_dies_immediately_to_sba() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[chimeric_coils(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, chimeric_coils(), 0);
    engine.apply(p0, PlayerAction::ChooseNumber(0)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_graveyard(&engine, p0, chimeric_coils()).is_some(),
        "0/0 creature dies immediately in main phase"
    );
}
