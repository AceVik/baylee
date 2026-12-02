//! `cards/artifacts/.../implement_of_combustion.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn implement_of_combustion() -> CardIndex {
    card_index("f4bd26d5-4448-451f-9909-b6dea1551af7")
}

fn chandra_the_firebrand() -> CardIndex {
    card_index("536c1112-694f-42f8-a7b1-604389e54a95")
}

/// `{R}`, Sacrifice deals 1 damage to target player or planeswalker, and when
/// put into a graveyard from the battlefield its controller draws a card.
#[test]
fn implement_of_combustion_burns_and_draws_when_put_into_graveyard() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[implement_of_combustion(), mountain()])
        .battlefield(1, &[chandra_the_firebrand()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let chandra = on_battlefield(&engine, p1, chandra_the_firebrand()).expect("Chandra on board");
    let lib_before = library_size(&engine, p0);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, implement_of_combustion(), 0);
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Implement targets");
    };
    assert!(options.contains(&chandra));
    assert!(player_options.contains(&p1));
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
    assert_eq!(library_size(&engine, p0), lib_before - 1);
}
