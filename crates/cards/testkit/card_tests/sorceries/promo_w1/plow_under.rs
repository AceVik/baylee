//! `crates/cards/sets/1999/src/uds/plow_under.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn plow_under() -> CardIndex {
    card_index("23b36aef-961f-4a78-9652-8594ad73102e")
}

/// Plow Under ({3}{G}{G}) puts two target lands (never nonlands) on top of
/// their owners' libraries, with the owner choosing their relative order
/// (CR 401.4).
#[test]
fn plow_under_puts_two_target_lands_on_top_of_owners_library_in_owners_order() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4028, forest())
        .battlefield(0, &[forest(); 5])
        .battlefield(1, &[plains(), island(), sol_ring()])
        .hand(0, &[plow_under()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = on_battlefield(&engine, p1, plains()).expect("P1 Plains");
    let p1_island = on_battlefield(&engine, p1, island()).expect("P1 Island");
    let p1_ring = on_battlefield(&engine, p1, sol_ring()).expect("P1 Sol Ring");
    let p1_lib_before = library_size(&engine, p1);

    cast_from_hand(&mut engine, p0, plow_under());
    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (2, 2));
    assert!(options.contains(&p1_plains));
    assert!(options.contains(&p1_island));
    assert!(!options.contains(&p1_ring), "nonland permanents excluded");

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_plains, p1_island],
                players: vec![],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange {
        player,
        cards,
        piles,
        prompt,
    } = engine.pending().clone()
    else {
        unreachable!("stopped on Arrange")
    };
    assert_eq!(player, p1, "the owner orders their own lands on top");
    assert_eq!(prompt, ArrangePrompt::Order);
    assert_eq!(cards.len(), 2);
    assert!(cards.contains(&p1_plains) && cards.contains(&p1_island));
    assert_eq!(
        piles,
        vec![ArrangePile::all_of(ArrangePlace::LibraryTop, 2)]
    );

    let top_order = vec![p1_island, p1_plains];
    engine
        .apply(
            p1,
            PlayerAction::Arrange {
                piles: vec![top_order.clone()],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(on_battlefield(&engine, p1, plains()).is_none());
    assert!(on_battlefield(&engine, p1, island()).is_none());
    assert_eq!(on_battlefield(&engine, p1, sol_ring()), Some(p1_ring));
    assert_eq!(library_size(&engine, p1), p1_lib_before + 2);
    let actual_top: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Library(p1))
        .iter()
        .rev()
        .take(2)
        .copied()
        .collect();
    assert_eq!(actual_top, top_order);
    assert!(in_graveyard(&engine, p0, plow_under()).is_some());
}
