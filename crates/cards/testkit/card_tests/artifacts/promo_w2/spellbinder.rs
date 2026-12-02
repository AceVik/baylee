#[allow(clippy::wildcard_imports)]
use super::*;

fn spellbinder() -> CardIndex {
    card_index("da50989e-4fd4-4353-afd5-9c1354330ec2")
}

#[test]
fn spellbinder_imprints_instant_and_casts_free_copy_on_combat_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest(), gray_ogre()])
        .hand(0, &[spellbinder(), lightning_bolt(), disenchant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let bolt = in_hand(&engine, p0, lightning_bolt()).unwrap();
    let dis = in_hand(&engine, p0, disenchant()).unwrap();

    // Cast Spellbinder ({3}), accept ETB Imprint, exile Lightning Bolt.
    for f in &all_on_battlefield(&engine, p0, forest())[..3] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *f })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, spellbinder());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    let choice = pass_to_card_choice(&mut engine);
    let Pending::ChooseCards {
        player, options, ..
    } = choice
    else {
        unreachable!();
    };
    assert_eq!(player, p0);
    assert!(options.contains(&bolt) && options.contains(&dis));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bolt],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&bolt)
    );

    // Next turn: equip Spellbinder ({4}) onto Gray Ogre, attack unblocked -> cast free copy of Bolt!
    advance_to_next_own_main(&mut engine, p0);
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, spellbinder(), 0);
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, stack_is_empty);

    let _ = attack_and_collect_blocks(&mut engine, ogre, p1);
    legends_kit::block(&mut engine, &[]);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::PlayFromExile,
                ..
            }
        )
    });
    let Pending::ChooseCards {
        min, max, options, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((min, max, options.len()), (0, 1, 1));
    let copy = options[0];
    assert_eq!(copy, bolt);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![copy],
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // 2 combat + 3 Bolt copy = 5 total damage, while original Bolt remains exiled with Spellbinder.
    assert_eq!(legends_kit::life(&engine, p1), 15);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&bolt)
    );
}

#[test]
fn spellbinder_etb_imprint_may_be_declined() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest()])
        .hand(0, &[spellbinder(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, spellbinder());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_hand(&engine, p0, lightning_bolt()).is_some());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .is_empty()
    );
}
