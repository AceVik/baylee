//! `crates/cards/sets/1997/src/por/cruel_fate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cruel_fate() -> CardIndex {
    card_index("e199e183-e857-4dc7-87f4-36b32c4dac96")
}

/// Cruel Fate ({4}{U}) looks at the top five cards of target opponent's
/// library, puts one into that player's graveyard, and puts the other four
/// back on top of their library in the caster's chosen order.
#[test]
fn cruel_fate_mills_one_of_opponents_top_five_and_reorders_the_rest_on_top() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4010, island())
        .battlefield(0, &[island(); 5])
        .hand(0, &[cruel_fate()])
        .hand(1, &[plains(), swamp(), mountain(), forest(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = hand_to_library_top(&mut engine, p1, plains());
    let p1_swamp = hand_to_library_top(&mut engine, p1, swamp());
    let p1_mountain = hand_to_library_top(&mut engine, p1, mountain());
    let p1_forest = hand_to_library_top(&mut engine, p1, forest());
    let p1_ring = hand_to_library_top(&mut engine, p1, sol_ring());
    let lib_before = library_size(&engine, p1);

    cast_from_hand(&mut engine, p0, cruel_fate());
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!(
            "expected target opponent choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(options, vec![p1], "Cruel Fate targets an opponent");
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
    assert_eq!(options.len(), 5);
    for id in [p1_plains, p1_swamp, p1_mountain, p1_forest, p1_ring] {
        assert!(options.contains(&id));
    }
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
        panic!(
            "expected top-library order choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(prompt, ArrangePrompt::Order);
    assert_eq!(cards.len(), 4);
    assert!(!cards.contains(&p1_ring));
    assert_eq!(
        piles,
        vec![ArrangePile::all_of(ArrangePlace::LibraryTop, 4)]
    );

    let new_top = vec![p1_plains, p1_forest, p1_swamp, p1_mountain];
    engine
        .apply(
            p0,
            PlayerAction::Arrange {
                piles: vec![new_top.clone()],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());
    assert!(in_graveyard(&engine, p0, sol_ring()).is_none());
    assert_eq!(library_size(&engine, p1), lib_before - 1);
    let actual_top: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Library(p1))
        .iter()
        .rev()
        .take(4)
        .copied()
        .collect();
    assert_eq!(actual_top, new_top);
    assert!(in_graveyard(&engine, p0, cruel_fate()).is_some());
}
