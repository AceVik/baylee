//! `cards/sorceries/promo_w3/commune_with_nature.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "d4ed4260-5f38-4b55-ba6e-9f54f04d2360"
fn commune_with_nature() -> CardIndex {
    card_index("d4ed4260-5f38-4b55-ba6e-9f54f04d2360")
}

/// `Commune with Nature` (`{G}`): looks at top five cards, lets you reveal a
/// creature card to put into hand, and puts the rest on bottom in chosen order.
#[test]
fn commune_with_nature_picks_creature_and_orders_rest_on_bottom() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest()])
        .hand(
            0,
            &[
                commune_with_nature(),
                plains(),
                island(),
                index::LLANOWAR_ELVES,
                mountain(),
                index::GRIZZLY_BEARS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let plains_id = in_hand(&engine, p0, plains()).unwrap();
    let island_id = in_hand(&engine, p0, island()).unwrap();
    let elf_id = in_hand(&engine, p0, index::LLANOWAR_ELVES).unwrap();
    let mountain_id = in_hand(&engine, p0, mountain()).unwrap();
    let bears_id = in_hand(&engine, p0, index::GRIZZLY_BEARS).unwrap();

    // Stack deterministic top 5: bears (top), mountain, elf, island, plains.
    hand_to_library_top(&mut engine, p0, plains());
    hand_to_library_top(&mut engine, p0, island());
    hand_to_library_top(&mut engine, p0, index::LLANOWAR_ELVES);
    hand_to_library_top(&mut engine, p0, mountain());
    hand_to_library_top(&mut engine, p0, index::GRIZZLY_BEARS);

    cast_from_hand(&mut engine, p0, commune_with_nature());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseCards prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (0, 1));
    assert_eq!(prompt, ChoicePrompt::PutIntoHand);
    assert_eq!(options.len(), 2, "only the two creature cards are offered");
    assert!(options.contains(&bears_id) && options.contains(&elf_id));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears_id],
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
            "expected bottom-order Arrange prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(cards.len(), 4);
    assert_eq!(piles[0].place, ArrangePlace::LibraryBottom);

    // First listed sits highest among bottomed cards; last listed becomes lib[0].
    engine
        .apply(
            p0,
            PlayerAction::Arrange {
                piles: vec![vec![elf_id, mountain_id, island_id, plains_id]],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(bears_id).unwrap().zone, Zone::Hand);
    assert!(
        engine.journal().entries().iter().any(|entry| matches!(
            &entry.event,
            GameEvent::Revealed { player, cards } if *player == p0 && cards == &[bears_id]
        )),
        "chosen creature card must be revealed"
    );
    let lib = engine.state().zones.list(ZoneLocation::Library(p0));
    assert_eq!(
        &lib[..4],
        &[plains_id, island_id, mountain_id, elf_id],
        "remaining four cards sit on bottom in chosen order"
    );
}
