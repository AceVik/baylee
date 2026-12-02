#[allow(clippy::wildcard_imports)]
use super::*;

fn rusted_relic() -> CardIndex {
    card_index("57b22bc3-23e8-4632-b10a-495fac5c77c7")
}

#[test]
fn rusted_relic_animates_under_metalcraft_and_reverts_when_below_three() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[rusted_relic(), plains(), plains()])
        .hand(0, &[ornithopter(), mox_ruby(), disenchant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let relic = on_battlefield(&engine, p0, rusted_relic()).unwrap();
    assert!(!types(&engine, relic).contains(TypeSet::CREATURE));

    // Cast 2nd artifact (Ornithopter): still only 2 artifacts -> noncreature.
    cast_with_floating(&mut engine, p0, ornithopter());
    pass_until(&mut engine, stack_is_empty);
    assert!(!types(&engine, relic).contains(TypeSet::CREATURE));

    // Cast 3rd artifact (Mox Ruby): Metalcraft turns Relic into 5/5 Golem artifact creature.
    cast_with_floating(&mut engine, p0, mox_ruby());
    pass_until(&mut engine, stack_is_empty);

    let ruby = on_battlefield(&engine, p0, mox_ruby()).unwrap();
    assert_eq!(pt(&engine, relic), (5, 5));
    let ty = types(&engine, relic);
    assert!(ty.contains(TypeSet::ARTIFACT) && ty.contains(TypeSet::CREATURE));
    assert!(
        engine
            .state()
            .object(relic)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::GOLEM)
    );

    let _ = attack_and_collect_blocks(&mut engine, relic, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 15);

    // Destroy Mox Ruby -> artifact count drops to 2 -> immediately stops being a creature.
    tap_lands(&mut engine, p0);
    cast_with_floating(&mut engine, p0, disenchant());
    let _ = aim_at(&mut engine, p0, ruby);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, mox_ruby()).is_some());
    assert!(!types(&engine, relic).contains(TypeSet::CREATURE));
}
