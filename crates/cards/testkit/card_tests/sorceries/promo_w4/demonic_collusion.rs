//! `cards/sorceries/promo_w4/demonic_collusion.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "53cbc12d-e182-4cde-8967-9b2664daa817"
fn demonic_collusion() -> CardIndex {
    card_index("53cbc12d-e182-4cde-8967-9b2664daa817")
}

/// `Demonic Collusion` (`{3}{B}{B}`, Buyback—Discard two cards): searches your
/// library for any card into hand; paying buyback discards two cards and returns
/// `Demonic Collusion` to hand on resolution, while declining puts it in graveyard.
#[test]
fn demonic_collusion_tutors_and_supports_discard_two_buyback() {
    let p0 = PlayerId::new(0);

    // Case 1: pay buyback (discard Plains and Island) -> tutor Sol Ring + return spell to hand.
    let mut paid = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), swamp()])
        .hand(
            0,
            &[
                demonic_collusion(),
                plains(),
                island(),
                forest(),
                sol_ring(),
            ],
        )
        .start();
    keep_mulligans(&mut paid);
    reach_main_phase(&mut paid, p0);

    let ring = in_hand(&paid, p0, sol_ring()).unwrap();
    let p0_plains = in_hand(&paid, p0, plains()).unwrap();
    let p0_island = in_hand(&paid, p0, island()).unwrap();
    hand_to_library_top(&mut paid, p0, sol_ring());

    cast_from_hand(&mut paid, p0, demonic_collusion());
    answer_buyback(&mut paid, p0, true);
    for discard in [p0_plains, p0_island] {
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            ..
        } = paid.pending().clone()
        else {
            panic!("expected buyback discard choice, got {:?}", paid.pending());
        };
        assert_eq!((player, min, max), (p0, 1, 1));
        assert!(options.contains(&discard));
        paid.apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discard],
            },
        )
        .unwrap();
    }

    pass_until(&mut paid, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = paid.pending().clone() else {
        panic!("expected SearchLibrary prompt, got {:?}", paid.pending());
    };
    assert!(options.contains(&ring));
    paid.apply(
        p0,
        PlayerAction::ChooseObjects {
            objects: vec![ring],
        },
    )
    .unwrap();
    pass_until(&mut paid, stack_is_empty);

    assert_eq!(paid.state().object(ring).unwrap().zone, Zone::Hand);
    assert!(in_graveyard(&paid, p0, plains()).is_some());
    assert!(in_graveyard(&paid, p0, island()).is_some());
    assert_bought_back(&paid, p0, demonic_collusion());

    // Case 2: decline buyback -> no cards discarded, spell goes to graveyard.
    let mut plain = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), swamp()])
        .hand(0, &[demonic_collusion(), plains(), island(), sol_ring()])
        .start();
    keep_mulligans(&mut plain);
    reach_main_phase(&mut plain, p0);

    let ring2 = in_hand(&plain, p0, sol_ring()).unwrap();
    hand_to_library_top(&mut plain, p0, sol_ring());

    cast_from_hand(&mut plain, p0, demonic_collusion());
    answer_buyback(&mut plain, p0, false);
    pass_until(&mut plain, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    plain
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ring2],
            },
        )
        .unwrap();
    pass_until(&mut plain, stack_is_empty);

    assert_eq!(plain.state().object(ring2).unwrap().zone, Zone::Hand);
    assert!(in_hand(&plain, p0, plains()).is_some());
    assert!(in_hand(&plain, p0, island()).is_some());
    assert_not_bought_back(&plain, p0, demonic_collusion());
}
