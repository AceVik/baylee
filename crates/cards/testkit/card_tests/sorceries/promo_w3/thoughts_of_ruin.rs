//! `cards/sorceries/promo_w3/thoughts_of_ruin.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "bb9e1d12-ebcc-4a8a-baef-9f69638a51cd"
fn thoughts_of_ruin() -> CardIndex {
    card_index("bb9e1d12-ebcc-4a8a-baef-9f69638a51cd")
}

/// `Thoughts of Ruin` (`{2}{R}{R}`): each player sacrifices a land of their
/// choice for each card in your hand on resolution (clamping to all lands when
/// a player controls fewer lands than your hand size).
#[test]
fn thoughts_of_ruin_sacrifices_lands_equal_to_your_hand_size() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Case 1: 2 cards remain in P0's hand -> both players sacrifice 2 lands.
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .battlefield(1, &[plains(), plains(), plains()])
        .hand(0, &[thoughts_of_ruin(), forest(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_mtns = all_on_battlefield(&engine, p0, mountain());
    let p1_plains = all_on_battlefield(&engine, p1, plains());

    cast_from_hand(&mut engine, p0, thoughts_of_ruin());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    // P0 controls 4 lands, sacrifices 2 -> keeps 2.
    let Pending::ChooseCards {
        player,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected P0 land keep prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        (player, min, max, prompt),
        (p0, 2, 2, ChoicePrompt::KeepLands)
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: p0_mtns[..2].to_vec(),
            },
        )
        .unwrap();

    // P1 controls 3 lands, sacrifices 2 -> keeps 1.
    let Pending::ChooseCards {
        player,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected P1 land keep prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        (player, min, max, prompt),
        (p1, 1, 1, ChoicePrompt::KeepLands)
    );
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_plains[0]],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(lands_of(&engine, p0).len(), 2);
    assert_eq!(lands_of(&engine, p1).len(), 1);

    // Case 2: 3 cards remain in P0's hand, P1 has only 2 lands -> P1 sacrifices all automatically.
    let mut clamped = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .battlefield(1, &[plains(), plains()])
        .hand(0, &[thoughts_of_ruin(), forest(), island(), swamp()])
        .start();
    keep_mulligans(&mut clamped);
    reach_main_phase(&mut clamped, p0);

    let c_mtns = all_on_battlefield(&clamped, p0, mountain());
    cast_from_hand(&mut clamped, p0, thoughts_of_ruin());
    pass_until(&mut clamped, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, min, max, ..
    } = clamped.pending().clone()
    else {
        panic!("expected P0 land keep prompt, got {:?}", clamped.pending());
    };
    assert_eq!((player, min, max), (p0, 1, 1));
    clamped
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![c_mtns[0]],
            },
        )
        .unwrap();
    pass_until(&mut clamped, stack_is_empty);

    assert_eq!(lands_of(&clamped, p0).len(), 1);
    assert_eq!(
        lands_of(&clamped, p1).len(),
        0,
        "P1's 2 lands were all sacrificed automatically when hand size was 3"
    );
}
