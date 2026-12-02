//! `cards/sorceries/promo_w3/seek_the_horizon.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "7537b482-7626-4b65-8b67-53b99baf1872"
fn seek_the_horizon() -> CardIndex {
    card_index("7537b482-7626-4b65-8b67-53b99baf1872")
}

/// `Seek the Horizon` (`{3}{G}`): searches your library for up to three basic
/// land cards (excluding nonbasic lands and nonlands), reveals them, and puts
/// them into your hand.
#[test]
fn seek_the_horizon_fetches_up_to_three_basic_lands_to_hand() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .hand(0, &[seek_the_horizon(), badlands(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let badlands_id = in_hand(&engine, p0, badlands()).unwrap();
    let bears_id = in_hand(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    hand_to_library_top(&mut engine, p0, badlands());
    hand_to_library_top(&mut engine, p0, index::GRIZZLY_BEARS);

    cast_from_hand(&mut engine, p0, seek_the_horizon());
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
    assert!(
        !options.contains(&badlands_id),
        "nonbasic Badlands must be excluded"
    );
    assert!(
        !options.contains(&bears_id),
        "nonland cards must be excluded"
    );
    assert!(options.len() >= 3);

    let picked = options[..3].to_vec();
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
        "found basic lands were revealed"
    );
}
