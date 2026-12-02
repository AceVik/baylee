//! `cards/artifacts/.../aethersphere_harvester.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn aethersphere_harvester() -> CardIndex {
    card_index("7b3e74ad-0179-480b-871c-9e3bc30a43ff")
}

/// ETB grants `{E}{E}`, Crew 1 turns it into a 3/5 flying artifact creature,
/// and paying `{E}` gives it lifelink until end of turn.
#[test]
fn aethersphere_harvester_generates_energy_crews_and_gains_lifelink() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[llanowar_elves(), plains(), plains(), plains()])
        .battlefield(1, &[hill_giant()])
        .hand(0, &[aethersphere_harvester()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, aethersphere_harvester());
    pass_until(&mut engine, stack_is_empty);

    let harvester =
        on_battlefield(&engine, p0, aethersphere_harvester()).expect("Harvester on board");
    assert_eq!(engine.state().players[0].energy, 2);
    assert!(!types(&engine, harvester).contains(TypeSet::CREATURE));

    // Next p0 turn so Harvester has no summoning sickness; Crew 1 and pay {E} for lifelink.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));

    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("Elves on board");
    activate(&mut engine, p0, aethersphere_harvester(), 0);
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![elf] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(types(&engine, harvester).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, harvester), (3, 5));
    assert!(keywords(&engine, harvester).contains(KeywordSet::FLYING));

    activate(&mut engine, p0, aethersphere_harvester(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].energy, 1);
    assert!(keywords(&engine, harvester).contains(KeywordSet::LIFELINK));

    // Grounded Hill Giant cannot block flying Harvester; combat gains 3 life.
    let giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");
    let blocks = attack_and_collect_blocks(&mut engine, harvester, p1);
    assert!(!blocks.iter().any(|opt| opt.blocker == giant));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[0].life, 23);
    assert_eq!(engine.state().players[1].life, 17);
}
