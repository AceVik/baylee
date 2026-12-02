#[allow(clippy::wildcard_imports)]
use super::*;

fn keldon_battlewagon() -> CardIndex {
    card_index("4a2df44b-5d36-4c4e-b982-836d9d7e0505")
}

#[test]
fn keldon_battlewagon_cant_block_pumps_tramples_and_sacrifices_at_end_of_combat() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[keldon_battlewagon(), earth_elemental()])
        .battlefield(1, &[gray_ogre(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wagon = on_battlefield(&engine, p0, keldon_battlewagon()).unwrap();
    let elemental = on_battlefield(&engine, p0, earth_elemental()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();

    let kw = keywords(&engine, wagon);
    assert!(kw.contains(KeywordSet::TRAMPLE) && kw.contains(KeywordSet::CANT_BLOCK));
    assert_eq!(pt(&engine, wagon), (0, 3));

    // Activate ability 2: tap an untapped creature you control for +X/+0 until EOT.
    activate(&mut engine, p0, keldon_battlewagon(), 2);
    let Pending::ChooseCards {
        player,
        prompt,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseCards CostTap, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(prompt, ChoicePrompt::CostTap);
    assert!(options.contains(&elemental));
    assert!(options.contains(&wagon));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elemental],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, elemental));
    assert_eq!(pt(&engine, wagon), (4, 3));

    // Attack with 4/3 Trample; blocked by 1/1 Llanowar Elves -> 3 trample damage to P1.
    let _ = attack_and_collect_blocks(&mut engine, wagon, p1);
    legends_kit::block(&mut engine, &[(elves, wagon)]);
    legends_kit::through_combat(&mut engine);

    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
    assert_eq!(legends_kit::life(&engine, p1), 17);
    assert!(
        in_graveyard(&engine, p0, keldon_battlewagon()).is_some(),
        "sacrificed at end of combat when it attacked"
    );
}

#[test]
fn keldon_battlewagon_cannot_be_declared_as_a_blocker() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[keldon_battlewagon()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let wagon = on_battlefield(&engine, p0, keldon_battlewagon()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let blocks = attack_and_collect_blocks(&mut engine, ogre, p0);
    assert!(
        !legends_kit::may_block(&blocks, wagon, ogre),
        "Keldon Battlewagon can't block"
    );
}
