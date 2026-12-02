//! `cards/sorceries/promo_w4/mystic_speculation.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "a58adf82-d9e2-4b47-933e-68180f280ba2"
fn mystic_speculation() -> CardIndex {
    card_index("a58adf82-d9e2-4b47-933e-68180f280ba2")
}

/// `Mystic Speculation` (`{U}`, Buyback `{2}`): scries 3 (ordering chosen cards
/// on top and bottom), returns to hand when buyback is paid, and goes to
/// graveyard when buyback is declined.
#[test]
fn mystic_speculation_scries_three_with_optional_buyback() {
    let p0 = PlayerId::new(0);

    // Case 1: pay buyback {2} -> scry 3 and return Mystic Speculation to hand.
    let mut paid = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island()])
        .hand(0, &[mystic_speculation(), plains(), mountain(), forest()])
        .start();
    keep_mulligans(&mut paid);
    reach_main_phase(&mut paid, p0);

    let p0_plains = in_hand(&paid, p0, plains()).unwrap();
    let p0_mtn = in_hand(&paid, p0, mountain()).unwrap();
    let p0_forest = in_hand(&paid, p0, forest()).unwrap();

    // Top-to-bottom: forest (top), mountain, plains.
    hand_to_library_top(&mut paid, p0, plains());
    hand_to_library_top(&mut paid, p0, mountain());
    hand_to_library_top(&mut paid, p0, forest());

    tap_all_mana(&mut paid, p0);
    cast_with_floating(&mut paid, p0, mystic_speculation());
    answer_buyback(&mut paid, p0, true);
    pass_until(&mut paid, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });

    let Pending::Arrange {
        player,
        cards,
        piles,
        ..
    } = paid.pending().clone()
    else {
        panic!("expected scry 3 Arrange prompt, got {:?}", paid.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(cards.len(), 3);
    assert_eq!(piles[0].place, ArrangePlace::LibraryTop);
    assert_eq!(piles[1].place, ArrangePlace::LibraryBottom);

    // Put Plains on top, Forest second from top, and Mountain on bottom.
    paid.apply(
        p0,
        PlayerAction::Arrange {
            piles: vec![vec![p0_plains, p0_forest], vec![p0_mtn]],
        },
    )
    .unwrap();
    pass_until(&mut paid, stack_is_empty);

    let lib = paid.state().zones.list(ZoneLocation::Library(p0));
    let n = lib.len();
    assert_eq!(lib[n - 1], p0_plains, "Plains placed on top");
    assert_eq!(lib[n - 2], p0_forest, "Forest placed second from top");
    assert_eq!(lib[0], p0_mtn, "Mountain placed on bottom");
    assert_bought_back(&paid, p0, mystic_speculation());

    // Case 2: decline buyback -> goes to graveyard after scry 3.
    let mut declined = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island()])
        .hand(0, &[mystic_speculation()])
        .start();
    keep_mulligans(&mut declined);
    reach_main_phase(&mut declined, p0);

    tap_all_mana(&mut declined, p0);
    cast_with_floating(&mut declined, p0, mystic_speculation());
    answer_buyback(&mut declined, p0, false);
    pass_until(&mut declined, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange { cards, .. } = declined.pending().clone() else {
        panic!(
            "expected scry 3 Arrange prompt, got {:?}",
            declined.pending()
        );
    };
    declined
        .apply(
            p0,
            PlayerAction::Arrange {
                piles: vec![cards, vec![]],
            },
        )
        .unwrap();
    pass_until(&mut declined, stack_is_empty);

    assert_not_bought_back(&declined, p0, mystic_speculation());
}
