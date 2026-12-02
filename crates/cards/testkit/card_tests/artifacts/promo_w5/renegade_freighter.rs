//! `cards/artifacts/.../renegade_freighter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn renegade_freighter() -> CardIndex {
    card_index("5e73c8d2-5cad-4201-b9ef-32be82797e3b")
}

/// Crew 2 turns Renegade Freighter into a 4/3 artifact creature, and attacking
/// pumps it to 5/4 with trample until end of turn.
#[test]
fn renegade_freighter_crews_two_and_pumps_with_trample_on_attack() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[renegade_freighter(), gray_ogre()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let freighter = on_battlefield(&engine, p0, renegade_freighter()).expect("Freighter on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let chump = on_battlefield(&engine, p1, llanowar_elves()).expect("p1 Elves on board");

    activate(&mut engine, p0, renegade_freighter(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ogre],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, freighter), (4, 3));

    let blocks = attack_and_collect_blocks(&mut engine, freighter, p1);
    assert!(!blocks.is_empty());
    assert_eq!(pt(&engine, freighter), (5, 4));
    assert!(keywords(&engine, freighter).contains(KeywordSet::TRAMPLE));

    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(chump, freighter)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert_eq!(engine.state().object(chump).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().players[1].life, 16);

    reach_their_main_phase(&mut engine, p1);
    assert!(!types(&engine, freighter).contains(TypeSet::CREATURE));
}
