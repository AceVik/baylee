//! `cards/artifacts/.../ovalchase_dragster.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ovalchase_dragster() -> CardIndex {
    card_index("345de988-4d26-4400-8202-225968db370f")
}

/// Crew 1 turns Ovalchase Dragster into a 6/1 trample haste artifact creature
/// that tramples excess damage over chump blockers.
#[test]
fn ovalchase_dragster_crews_one_and_tramples_on_cast_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[llanowar_elves(), forest(), forest(), forest(), forest()],
        )
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[ovalchase_dragster()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, ovalchase_dragster());
    pass_until(&mut engine, stack_is_empty);

    let dragster = on_battlefield(&engine, p0, ovalchase_dragster()).expect("Dragster on board");
    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("p0 Elves on board");
    let chump = on_battlefield(&engine, p1, llanowar_elves()).expect("p1 Elves on board");

    activate(&mut engine, p0, ovalchase_dragster(), 0);
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![elf] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, dragster), (6, 1));
    assert!(keywords(&engine, dragster).contains(KeywordSet::TRAMPLE));
    assert!(keywords(&engine, dragster).contains(KeywordSet::HASTE));

    let _ = attack_and_collect_blocks(&mut engine, dragster, p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(chump, dragster)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    // 1/1 chump trades with 6/1 Dragster, trampling 5 excess damage through to p1.
    assert_eq!(engine.state().object(chump).unwrap().zone, Zone::Graveyard);
    assert_eq!(
        engine.state().object(dragster).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(engine.state().players[1].life, 15);
}
