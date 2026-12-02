//! `cards/sorceries/promo_w3/three_dreams.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "b3f9da94-c822-49b8-a1fc-be82189206af"
fn three_dreams() -> CardIndex {
    card_index("b3f9da94-c822-49b8-a1fc-be82189206af")
}

/// `Three Dreams` (`{4}{W}`): searches your library for up to three Aura cards
/// with different names (excluding non-Aura enchantments and deduplicating
/// repeated names), reveals them, and puts them into your hand.
#[test]
fn three_dreams_searches_for_up_to_three_distinct_aura_names() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), plains(), plains()])
        .hand(
            0,
            &[
                three_dreams(),
                rancor(),
                rancor(),
                index::VIGILANCE,
                index::SERPENT_SKIN,
                fastbond(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let fastbond_id = in_hand(&engine, p0, fastbond()).unwrap();
    let vigilance_id = in_hand(&engine, p0, index::VIGILANCE).unwrap();
    let serpent_skin_id = in_hand(&engine, p0, index::SERPENT_SKIN).unwrap();

    // Put both Rancors, Vigilance, Serpent Skin, and non-Aura Fastbond into library.
    hand_to_library_top(&mut engine, p0, rancor());
    hand_to_library_top(&mut engine, p0, rancor());
    hand_to_library_top(&mut engine, p0, index::VIGILANCE);
    hand_to_library_top(&mut engine, p0, index::SERPENT_SKIN);
    hand_to_library_top(&mut engine, p0, fastbond());

    cast_from_hand(&mut engine, p0, three_dreams());
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected SearchLibrary prompt, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max), (p0, 0, 3));
    assert_eq!(
        options.len(),
        3,
        "duplicate Rancor is deduplicated so only 3 distinct Aura names are offered"
    );
    assert!(options.contains(&vigilance_id) && options.contains(&serpent_skin_id));
    assert!(
        !options.contains(&fastbond_id),
        "non-Aura enchantment Fastbond is excluded"
    );

    let picked = options.clone();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: picked.clone(),
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    for &id in &picked {
        assert_eq!(engine.state().object(id).unwrap().zone, Zone::Hand);
    }
    assert!(
        engine.journal().entries().iter().any(|entry| matches!(
            &entry.event,
            GameEvent::Revealed { player, cards } if *player == p0 && cards.len() == 3
        )),
        "all three chosen Auras were revealed"
    );
}
