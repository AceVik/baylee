//! `cards/sorceries/promo_w3/dimir_machinations.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "cab67380-4e1a-4210-a98b-d2a21022b4b7"
fn dimir_machinations() -> CardIndex {
    card_index("cab67380-4e1a-4210-a98b-d2a21022b4b7")
}

/// `Dimir Machinations` (`{2}{B}`): looks at top three cards of target player's
/// library, exiles any number of them, and puts the rest back in any order.
#[test]
fn dimir_machinations_exiles_chosen_and_reorders_rest_of_top_three() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp()])
        .hand(0, &[dimir_machinations()])
        .hand(1, &[plains(), island(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let plains_id = in_hand(&engine, p1, plains()).unwrap();
    let island_id = in_hand(&engine, p1, island()).unwrap();
    let mountain_id = in_hand(&engine, p1, mountain()).unwrap();

    // Stack P1's top 3: mountain (top), island, plains.
    hand_to_library_top(&mut engine, p1, plains());
    hand_to_library_top(&mut engine, p1, island());
    hand_to_library_top(&mut engine, p1, mountain());

    cast_from_hand(&mut engine, p0, dimir_machinations());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();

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
        panic!("expected exile choice prompt, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max), (p0, 0, 3));
    assert_eq!(options.len(), 3);
    assert!(
        options.contains(&plains_id)
            && options.contains(&island_id)
            && options.contains(&mountain_id)
    );

    // Exile only the Island; reorder Plains on top and Mountain beneath it.
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![island_id],
            },
        )
        .unwrap();

    let Pending::Arrange {
        player,
        cards,
        piles,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected top-order Arrange prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(cards.len(), 2);
    assert_eq!(piles[0].place, ArrangePlace::LibraryTop);

    engine
        .apply(
            p0,
            PlayerAction::Arrange {
                piles: vec![vec![plains_id, mountain_id]],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(island_id).unwrap().zone, Zone::Exile);
    let lib = engine.state().zones.list(ZoneLocation::Library(p1));
    let n = lib.len();
    assert_eq!(lib[n - 1], plains_id, "Plains sits on top of P1's library");
    assert_eq!(lib[n - 2], mountain_id, "Mountain sits second from top");
}

/// `Dimir Machinations` Transmute (`{1}{B}{B}`, discard): searches library for
/// a card with mana value 3 and puts it into hand, excluding other mana values.
#[test]
fn dimir_machinations_transmutes_for_mana_value_three_card() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp()])
        .hand(
            0,
            &[
                dimir_machinations(),
                counsel_of_the_soratami(),
                index::GRIZZLY_BEARS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let counsel = in_hand(&engine, p0, counsel_of_the_soratami()).unwrap();
    let bears = in_hand(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    hand_to_library_top(&mut engine, p0, index::GRIZZLY_BEARS);
    hand_to_library_top(&mut engine, p0, counsel_of_the_soratami());

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, dimir_machinations(), 0);
    assert!(in_graveyard(&engine, p0, dimir_machinations()).is_some());

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected SearchLibrary prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![counsel],
        "only the MV-3 Counsel of the Soratami matches transmute"
    );
    assert!(!options.contains(&bears));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![counsel],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(counsel).unwrap().zone, Zone::Hand);
}
