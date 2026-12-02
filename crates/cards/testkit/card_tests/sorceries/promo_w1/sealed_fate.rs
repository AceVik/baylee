//! `crates/cards/sets/1996/src/mir/sealed_fate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sealed_fate() -> CardIndex {
    card_index("0b9b5856-9396-4a55-8675-58cd171df708")
}

/// Sealed Fate ({X}{U}{B}) looks at the top X cards of target opponent's
/// library, exiles one of them, and puts the rest back on top of that
/// player's library in the caster's chosen order.
#[test]
fn sealed_fate_exiles_one_of_opponents_top_x_and_reorders_the_rest_on_top() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4038, forest())
        .battlefield(0, &[island(), island(), swamp(), swamp(), swamp()])
        .hand(0, &[sealed_fate()])
        .hand(1, &[plains(), mountain(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = hand_to_library_top(&mut engine, p1, plains());
    let p1_mountain = hand_to_library_top(&mut engine, p1, mountain());
    let p1_ring = hand_to_library_top(&mut engine, p1, sol_ring());
    let lib_before = library_size(&engine, p1);

    cast_from_hand(&mut engine, p0, sealed_fate());
    let Pending::ChooseNumber { player, max, .. } = engine.pending().clone() else {
        panic!("expected X choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(max, 3, "5 lands pay {{3}}{{U}}{{B}}");
    engine.apply(p0, PlayerAction::ChooseNumber(3)).unwrap();

    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!(
            "expected target opponent choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(options, vec![p1], "Sealed Fate targets an opponent");
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 3);
    assert!(options.contains(&p1_plains));
    assert!(options.contains(&p1_mountain));
    assert!(options.contains(&p1_ring));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p1_ring],
            },
        )
        .unwrap();

    let Pending::Arrange {
        player,
        cards,
        piles,
        prompt,
    } = engine.pending().clone()
    else {
        panic!("expected Arrange prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(prompt, ArrangePrompt::Order);
    assert_eq!(cards.len(), 2);
    assert!(!cards.contains(&p1_ring));
    assert_eq!(
        piles,
        vec![ArrangePile::all_of(ArrangePlace::LibraryTop, 2)]
    );

    let new_top = vec![p1_plains, p1_mountain];
    engine
        .apply(
            p0,
            PlayerAction::Arrange {
                piles: vec![new_top.clone()],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(exiled(&engine, p1, sol_ring()), 1);
    assert_eq!(library_size(&engine, p1), lib_before - 1);
    let actual_top: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Library(p1))
        .iter()
        .rev()
        .take(2)
        .copied()
        .collect();
    assert_eq!(actual_top, new_top);
    assert!(in_graveyard(&engine, p0, sealed_fate()).is_some());
}
