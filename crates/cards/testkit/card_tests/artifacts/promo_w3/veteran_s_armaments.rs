#[allow(clippy::wildcard_imports)]
use super::*;

fn veteran_s_armaments() -> CardIndex {
    card_index("a671f8ca-1177-4511-9d51-ca4ff12a5104")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn veterans_armaments_attaches_to_soldier_and_pumps_by_attacking_count() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                veteran_s_armaments(),
                plains(),
                gray_ogre(),
                llanowar_elves(),
            ],
        )
        .hand(0, &[benalish_hero()])
        .battlefield(1, &[hill_giant(), canopy_spider()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let armaments = on_battlefield(&engine, p0, veteran_s_armaments()).unwrap();
    assert!(types(&engine, armaments).contains(TypeSet::KINDRED));

    // Cast Soldier -> auto-attaches Armaments via ETB MayDo trigger.
    cast_from_hand(&mut engine, p0, benalish_hero());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Wait a turn cycle so Benalish Hero loses summoning sickness, then attack with 3 creatures.
    next_own_main(&mut engine, p0);
    let hero = on_battlefield(&engine, p0, benalish_hero()).unwrap();
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (hero, baylee_core::ids::Defender::Player(p1)),
                    (ogre, baylee_core::ids::Defender::Player(p1)),
                    (elves, baylee_core::ids::Defender::Player(p1)),
                ],
            },
        )
        .unwrap();
    for _ in 0..100 {
        match engine.pending().clone() {
            Pending::ChooseBlockers { .. } => break,
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseCards { player, .. } => {
                engine
                    .apply(player, PlayerAction::ChooseObjects { objects: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected before ChooseBlockers: {other:?}"),
        }
    }

    // Trigger resolved: Hero gets +3/+3 for the 3 attacking creatures -> 4/4, dealing 4+2+1 = 7 damage.
    assert_eq!(pt(&engine, hero), (4, 4));
    assert_eq!(pt(&engine, ogre), (2, 2));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 13);

    // Advance so Hero untaps, then on P1's turn P1 attacks with 2 creatures; Hero blocks 3/3 Hill Giant -> gets +2/+2 (3/3) and trades.
    next_own_main(&mut engine, p0);
    reach_their_main_phase(&mut engine, p1);
    let giant = on_battlefield(&engine, p1, hill_giant()).unwrap();
    let spider = on_battlefield(&engine, p1, canopy_spider()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (giant, baylee_core::ids::Defender::Player(p0)),
                    (spider, baylee_core::ids::Defender::Player(p0)),
                ],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(hero, giant)],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, hero), (3, 3));
    legends_kit::through_combat(&mut engine);

    assert!(in_graveyard(&engine, p1, hill_giant()).is_some());
    assert!(in_graveyard(&engine, p0, benalish_hero()).is_some());
}
