//! `cards/sorceries/promo_w4/fathom_trawl.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "7b002cae-ee7d-400d-af9c-445eb10f1f0c"
fn fathom_trawl() -> CardIndex {
    card_index("7b002cae-ee7d-400d-af9c-445eb10f1f0c")
}

/// `Fathom Trawl` (`{3}{U}{U}`): reveals from top of library until three
/// nonland cards are revealed, puts those three into hand, and puts the
/// revealed lands on the bottom in any order.
#[test]
fn fathom_trawl_reveals_three_nonlands_to_hand_and_bottoms_revealed_lands() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island(), island(), island()])
        .hand(
            0,
            &[
                fathom_trawl(),
                sol_ring(),
                mountain(),
                index::GRIZZLY_BEARS,
                plains(),
                index::ORNITHOPTER,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = in_hand(&engine, p0, sol_ring()).unwrap();
    let mtn = in_hand(&engine, p0, mountain()).unwrap();
    let bears = in_hand(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let plains_id = in_hand(&engine, p0, plains()).unwrap();
    let thopter = in_hand(&engine, p0, index::ORNITHOPTER).unwrap();

    // Top-to-bottom: sol_ring (1st), mountain, bears (2nd), plains, thopter (3rd).
    hand_to_library_top(&mut engine, p0, index::ORNITHOPTER);
    hand_to_library_top(&mut engine, p0, plains());
    hand_to_library_top(&mut engine, p0, index::GRIZZLY_BEARS);
    hand_to_library_top(&mut engine, p0, mountain());
    hand_to_library_top(&mut engine, p0, sol_ring());

    cast_from_hand(&mut engine, p0, fathom_trawl());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });

    let Pending::Arrange {
        player,
        cards,
        piles,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected bottom-order Arrange prompt for revealed lands, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(cards.len(), 2);
    assert!(cards.contains(&mtn) && cards.contains(&plains_id));
    assert_eq!(piles[0].place, ArrangePlace::LibraryBottom);

    engine
        .apply(
            p0,
            PlayerAction::Arrange {
                piles: vec![vec![mtn, plains_id]],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(ring).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(bears).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(thopter).unwrap().zone, Zone::Hand);
    let lib = engine.state().zones.list(ZoneLocation::Library(p0));
    assert_eq!(
        &lib[..2],
        &[plains_id, mtn],
        "revealed lands sit on bottom of library in chosen order"
    );
}
