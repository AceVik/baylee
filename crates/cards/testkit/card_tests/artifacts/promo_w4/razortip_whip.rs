//! `cards/artifacts/.../razortip_whip.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn razortip_whip() -> CardIndex {
    card_index("44cf7fd5-721f-41f4-ae78-cf93afeff5f1")
}

fn chandra_the_firebrand() -> CardIndex {
    card_index("536c1112-694f-42f8-a7b1-604389e54a95")
}

/// `{1}, {T}` deals 1 damage to target opponent or planeswalker (never a creature
/// or yourself).
#[test]
fn razortip_whip_pings_opponent_or_planeswalker_and_not_creatures() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[razortip_whip(), gray_ogre(), plains()])
        .battlefield(1, &[chandra_the_firebrand(), hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let chandra = on_battlefield(&engine, p1, chandra_the_firebrand()).expect("Chandra on board");
    let opp_giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    // Ping opponent's planeswalker after checking creatures & p0 are excluded.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, razortip_whip(), 0);
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected target prompt, got {:?}", engine.pending());
    };
    assert!(options.contains(&chandra));
    assert!(!options.contains(&opp_giant));
    assert_eq!(player_options, vec![p1]);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![chandra],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, chandra, CounterKind::Loyalty), 2);

    // Next turn, ping opponent directly.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, razortip_whip(), 0);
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

    assert_eq!(engine.state().players[1].life, 19);
}
