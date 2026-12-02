#[allow(clippy::wildcard_imports)]
use super::*;

fn matsu_tribe_birdstalker() -> CardIndex {
    card_index("4c90ca5c-551c-4da5-9482-62521b1ae17c")
}

#[test]
fn matsu_tribe_birdstalker_gains_reach_to_block_flyer_and_freezes_damaged_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[matsu_tribe_birdstalker(), forest()])
        .battlefield(1, &[wind_drake()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let stalker = on_battlefield(&engine, p0, matsu_tribe_birdstalker()).expect("Birdstalker out");
    assert_eq!(pt(&engine, stalker), (2, 2));
    assert!(!keywords(&engine, stalker).contains(KeywordSet::REACH));

    reach_their_main_phase(&mut engine, p1);
    let drake = on_battlefield(&engine, p1, wind_drake()).expect("Wind Drake out");

    // Advance to p1's attack and activate {G} (ability 1) in response to block the flyer.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(drake, Defender::Player(p0))],
            },
        )
        .unwrap();
    // p1 passes priority in DeclareAttackers; p0 gets priority to grant reach before blockers.
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, matsu_tribe_birdstalker(), 1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert!(keywords(&engine, stalker).contains(KeywordSet::REACH));
    let Pending::ChooseBlockers { blockers, .. } = engine.pending().clone() else {
        panic!("expected ChooseBlockers");
    };
    assert!(blockers.iter().any(|b| b.blocker == stalker));
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(stalker, drake)],
            },
        )
        .unwrap();

    // Both 2/2 creatures trade in combat damage after Reach allows the block.
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert!(in_graveyard(&engine, p1, wind_drake()).is_some());
    assert!(in_graveyard(&engine, p0, matsu_tribe_birdstalker()).is_some());
}

#[test]
fn matsu_tribe_birdstalker_taps_damaged_creature_and_suppresses_next_untap() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[matsu_tribe_birdstalker()])
        .battlefield(1, &[glacial_wall()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let stalker = on_battlefield(&engine, p0, matsu_tribe_birdstalker()).expect("Birdstalker out");
    let wall = on_battlefield(&engine, p1, glacial_wall()).expect("Glacial Wall out");

    let offered = attack_and_collect_blocks(&mut engine, stalker, p1);
    assert!(offered.iter().any(|b| b.blocker == wall));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(wall, stalker)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert!(is_tapped(&engine, wall));
    reach_their_main_phase(&mut engine, p1);
    assert!(
        is_tapped(&engine, wall),
        "creature dealt combat damage by Birdstalker does not untap during next untap step"
    );
}
