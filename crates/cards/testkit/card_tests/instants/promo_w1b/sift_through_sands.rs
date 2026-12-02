//! `cards/instants/promo_w1b/sift_through_sands.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn sift_through_sands() -> CardIndex {
    card_index("4f5978a6-40c2-49df-8277-48a6d4f6f23e")
}

#[test]
fn sift_through_sands_draws_two_discards_one_and_requires_both_named_spells() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            index::REACH_THROUGH_MISTS,
            sift_through_sands(),
            forest(),
            island(),
            mountain(),
            index::THE_UNSPEAKABLE,
        ],
        &[],
    );
    kit::replace_library(
        &mut engine,
        lk::P0,
        &[forest(), island(), mountain(), index::THE_UNSPEAKABLE],
    );

    // Cast only Reach Through Mists (missing Peer Through Depths).
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut engine, lk::P0, index::REACH_THROUGH_MISTS);
    lk::settle(&mut engine);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, lk::P0, sift_through_sands());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!();
    };
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert!(on_battlefield(&engine, lk::P0, index::THE_UNSPEAKABLE).is_none());
    assert!(
        in_hand(&engine, lk::P0, island()).is_some()
            || in_graveyard(&engine, lk::P0, island()).is_some()
    );
}

#[test]
fn sift_through_sands_finds_the_unspeakable_after_peer_and_reach_this_turn() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            index::REACH_THROUGH_MISTS,
            index::PEER_THROUGH_DEPTHS,
            sift_through_sands(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
            index::THE_UNSPEAKABLE,
        ],
        &[],
    );
    kit::replace_library(
        &mut engine,
        lk::P0,
        &[
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
            index::THE_UNSPEAKABLE,
        ],
    );

    // 1. Cast Reach Through Mists.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut engine, lk::P0, index::REACH_THROUGH_MISTS);
    lk::settle(&mut engine);

    // 2. Cast Peer Through Depths, choosing none so The Unspeakable stays in library.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, index::PEER_THROUGH_DEPTHS);
    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::ChooseCards { .. } => {
                engine
                    .apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
                    .unwrap();
            }
            Pending::Arrange { cards, piles, .. } => {
                let arrangement =
                    baylee_engine::choice::default_arrangement(&cards, &piles).unwrap();
                engine
                    .apply(lk::P0, PlayerAction::Arrange { piles: arrangement })
                    .unwrap();
            }
            _ => break,
        }
    }

    // 3. Cast Sift Through Sands -> discard 1 -> accept search -> put The Unspeakable onto battlefield.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, lk::P0, sift_through_sands());
    let mut discarded = false;
    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::ChooseCards {
                options, prompt, ..
            } => {
                let _ = prompt;
                if discarded {
                    let unspeakable = options
                        .iter()
                        .copied()
                        .find(|&id| {
                            engine
                                .state()
                                .object(id)
                                .and_then(|o| o.card)
                                .map(|c| c.index)
                                == Some(index::THE_UNSPEAKABLE)
                        })
                        .expect("The Unspeakable must be in search options");
                    engine
                        .apply(
                            lk::P0,
                            PlayerAction::ChooseObjects {
                                objects: vec![unspeakable],
                            },
                        )
                        .unwrap();
                } else {
                    discarded = true;
                    let pick = options
                        .iter()
                        .copied()
                        .find(|&id| {
                            engine
                                .state()
                                .object(id)
                                .and_then(|o| o.card)
                                .map(|c| c.index)
                                != Some(index::THE_UNSPEAKABLE)
                        })
                        .unwrap_or(options[0]);
                    engine
                        .apply(
                            lk::P0,
                            PlayerAction::ChooseObjects {
                                objects: vec![pick],
                            },
                        )
                        .unwrap();
                }
            }
            Pending::YesNo { .. } => lk::yes_no(&mut engine, true),
            _ => break,
        }
    }

    assert!(on_battlefield(&engine, lk::P0, index::THE_UNSPEAKABLE).is_some());
}
