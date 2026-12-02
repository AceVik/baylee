//! `cards/sorceries/promo_w3/enshrined_memories.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "7b77fb85-a6d8-4f3e-8493-99ec5b5a6d67"
fn enshrined_memories() -> CardIndex {
    card_index("7b77fb85-a6d8-4f3e-8493-99ec5b5a6d67")
}

/// `Enshrined Memories` (`{X}{G}`): reveals the top X cards of your library,
/// puts all creature cards revealed into your hand, and puts the rest on the
/// bottom of your library in any order.
#[test]
fn enshrined_memories_puts_all_revealed_creatures_in_hand_and_bottoms_rest() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest(), forest()])
        .hand(
            0,
            &[
                enshrined_memories(),
                plains(),
                index::GRIZZLY_BEARS,
                mountain(),
                index::LLANOWAR_ELVES,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let plains_id = in_hand(&engine, p0, plains()).unwrap();
    let bears_id = in_hand(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let mountain_id = in_hand(&engine, p0, mountain()).unwrap();
    let elf_id = in_hand(&engine, p0, index::LLANOWAR_ELVES).unwrap();

    // Stack deterministic top 4: elf (top), mountain, bears, plains.
    hand_to_library_top(&mut engine, p0, plains());
    hand_to_library_top(&mut engine, p0, index::GRIZZLY_BEARS);
    hand_to_library_top(&mut engine, p0, mountain());
    hand_to_library_top(&mut engine, p0, index::LLANOWAR_ELVES);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, enshrined_memories());
    assert!(matches!(engine.pending(), Pending::ChooseNumber { .. }));
    engine.apply(p0, PlayerAction::ChooseNumber(4)).unwrap();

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
            "expected bottom-order Arrange prompt for noncreatures, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(cards.len(), 2);
    assert!(cards.contains(&mountain_id) && cards.contains(&plains_id));
    assert_eq!(piles[0].place, ArrangePlace::LibraryBottom);

    engine
        .apply(
            p0,
            PlayerAction::Arrange {
                piles: vec![vec![mountain_id, plains_id]],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(elf_id).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(bears_id).unwrap().zone, Zone::Hand);
    assert!(
        engine.journal().entries().iter().any(|entry| matches!(
            &entry.event,
            GameEvent::Revealed { player, cards } if *player == p0 && cards.len() == 4
        )),
        "all four inspected cards were revealed"
    );
    let lib = engine.state().zones.list(ZoneLocation::Library(p0));
    assert_eq!(
        &lib[..2],
        &[plains_id, mountain_id],
        "noncreature cards sit on bottom in chosen order"
    );
}
