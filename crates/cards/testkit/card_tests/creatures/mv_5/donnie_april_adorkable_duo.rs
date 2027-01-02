//! `donnie_april_adorkable_duo.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// With both modes chosen the two players have to be different: one draws,
/// the other gets a card back of their own choice.
#[test]
fn the_two_modes_have_different_players() {
    let duo = card_index("7b33368f-0668-4233-8bbf-725c66c771cb");
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[duo],
        &[index::LIGHTNING_BOLT, index::GRIZZLY_BEARS],
    );
    let bolt = lk::into_graveyard(&mut e, P1, index::LIGHTNING_BOLT);
    let bears = lk::into_graveyard(&mut e, P1, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut e, P0, duo);
    let held = lk::cards_in_hand(&e, P0);
    let mut aimed = Vec::new();
    for _ in 0..20 {
        match e.pending().clone() {
            Pending::Priority { .. } if stack_is_empty(&e) => break,
            Pending::Priority { .. } => lk::pass_once(&mut e),
            Pending::ChooseCastMode {
                player, options, ..
            } => {
                let both = usize::try_from(options.last().unwrap().index).unwrap();
                e.apply(player, PlayerAction::ChooseMode(both)).unwrap();
            }
            Pending::ChoosePlayer { player, options } => {
                let to = if aimed.is_empty() { P0 } else { P1 };
                assert!(!options.iter().any(|o| aimed.contains(o)));
                aimed.push(to);
                e.apply(player, PlayerAction::ChoosePlayer(to)).unwrap();
            }
            Pending::ChooseTargets { player_options, .. } => {
                let to = if aimed.is_empty() { P0 } else { P1 };
                assert!(!player_options.iter().any(|o| aimed.contains(o)));
                aimed.push(to);
                lk::aim(&mut e, &[], &[to]);
            }
            Pending::ChooseCards {
                player, options, ..
            } => {
                assert_eq!((player, options.as_slice()), (P1, [bolt].as_slice()));
                lk::choose(&mut e, &[bolt]);
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_eq!(aimed, [P0, P1]);
    assert_eq!(lk::cards_in_hand(&e, P0), held + 2);
    assert_eq!(lk::zone_of(&e, bolt), Zone::Hand);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
}
