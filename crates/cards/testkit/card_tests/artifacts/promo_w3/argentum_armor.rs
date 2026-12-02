#[allow(clippy::wildcard_imports)]
use super::*;

fn argentum_armor() -> CardIndex {
    card_index("d0a1f39b-cda4-4925-83f8-2161f575edfb")
}

#[test]
fn argentum_armor_gives_plus_six_plus_six_and_destroys_any_permanent_on_attack() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                argentum_armor(),
                llanowar_elves(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[gray_ogre(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let mtn = on_battlefield(&engine, p1, mountain()).unwrap();

    tap_lands(&mut engine, p0);
    activate(&mut engine, p0, argentum_armor(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, elves), (7, 7));

    // Attack with equipped Elves: destroy trigger offers opponent's creature AND land (any permanent).
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(elves, baylee_core::ids::Defender::Player(p1))],
            },
        )
        .unwrap();
    let options = pass_until_targets(&mut engine, p0);
    assert!(options.contains(&ogre));
    assert!(options.contains(&mtn), "Argentum Armor can target lands");
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
    assert!(on_battlefield(&engine, p1, mountain()).is_some());

    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 13);
}
