//! `crates/cards/sets/2001/src/pls/sawtooth_loon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn sawtooth_loon() -> CardIndex {
    card_index("b917e472-2550-4381-b756-45487c2c187a")
}

/// Sawtooth Loon ({2}{W}{U} 2/2 Bird, Flying):
/// ETB returns a white or blue creature you control to its owner's hand,
/// and draws two cards then puts two cards from your hand on the bottom of
/// your library.
#[test]
fn sawtooth_loon_bounces_white_or_blue_creature_and_draws_two_bottoms_two() {
    let mut e = lk::game(
        SEED,
        &[index::SAVANNAH_LIONS, index::GRIZZLY_BEARS],
        &[index::MERFOLK_OF_THE_PEARL_TRIDENT],
        &[sawtooth_loon(), island(), swamp()],
        &[],
    );
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let opp_merfolk = lk::obj(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT);
    let hand_island = in_hand(&e, lk::P0, island()).unwrap();
    let hand_swamp = in_hand(&e, lk::P0, swamp()).unwrap();

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    cast_with_floating(&mut e, lk::P0, sawtooth_loon());

    let mut saw_order = false;
    let mut saw_bounce = false;
    let mut saw_bottom = false;
    let mut saw_arrange = false;
    for _ in 0..40 {
        if at_rest(&e, lk::P0) {
            break;
        }
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseCards {
                player,
                options,
                min,
                max,
                prompt,
                ..
            } => {
                assert_eq!(player, lk::P0);
                if prompt == ChoicePrompt::PutOnBottom {
                    assert_eq!((min, max), (2, 2));
                    assert!(options.contains(&hand_island));
                    assert!(options.contains(&hand_swamp));
                    e.apply(
                        lk::P0,
                        PlayerAction::ChooseObjects {
                            objects: vec![hand_island, hand_swamp],
                        },
                    )
                    .unwrap();
                    saw_bottom = true;
                } else {
                    assert_eq!((min, max), (1, 1));
                    let loon = lk::obj(&e, lk::P0, sawtooth_loon());
                    assert!(options.contains(&lions), "your white creature is offered");
                    assert!(options.contains(&loon), "Sawtooth Loon itself is offered");
                    assert!(!options.contains(&bears), "green creature is excluded");
                    assert!(
                        !options.contains(&opp_merfolk),
                        "opponent's blue creature is excluded"
                    );
                    e.apply(
                        lk::P0,
                        PlayerAction::ChooseObjects {
                            objects: vec![lions],
                        },
                    )
                    .unwrap();
                    saw_bounce = true;
                }
            }
            Pending::Arrange {
                player,
                cards,
                prompt,
                ..
            } => {
                assert_eq!(player, lk::P0);
                assert_eq!(cards.len(), 2);
                if prompt == ArrangePrompt::TriggerOrder {
                    e.apply(lk::P0, PlayerAction::Arrange { piles: vec![cards] })
                        .unwrap();
                    saw_order = true;
                } else {
                    e.apply(
                        lk::P0,
                        PlayerAction::Arrange {
                            piles: vec![vec![hand_island, hand_swamp]],
                        },
                    )
                    .unwrap();
                    saw_arrange = true;
                }
            }
            other => panic!("unexpected pending during Sawtooth Loon ETB: {other:?}"),
        }
    }

    let _ = saw_order;
    assert!(saw_bounce && saw_bottom && saw_arrange);
    let loon = lk::obj(&e, lk::P0, sawtooth_loon());
    assert!(keywords(&e, loon).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, loon), (2, 2));
    assert!(on_battlefield(&e, lk::P0, index::SAVANNAH_LIONS).is_none());
    assert!(in_hand(&e, lk::P0, index::SAVANNAH_LIONS).is_some());
    assert!(on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT).is_some());
    assert_eq!(hand_size(&e, lk::P0), 3, "2 drawn + bounced Lions");
    assert_eq!(library_size(&e, lk::P0), 60, "2 drawn, 2 put on bottom");
    let lib = e.state().zones.list(ZoneLocation::Library(lk::P0));
    assert_eq!(lib[0], hand_swamp);
    assert_eq!(lib[1], hand_island);
}
