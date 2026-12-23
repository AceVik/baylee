//! Firestorm: X cards go, X targets each take X.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("157813c8-af83-41b5-9ffb-4abd167c1bfc")
}

/// "As an additional cost to cast this spell, discard X cards. Firestorm deals X damage to each of X
/// targets."
#[test]
fn two_cards_burn_two_targets_for_two_each() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let hand = [card(), forest(), swamp(), plains()];
    let mut e = kit::game_now(SEED, &[], &[bears, giant], &hand, &[]);
    let [bear, giant] = [bears, giant].map(|c| kit::obj(&e, P1, c));
    let discards = [forest(), swamp()].map(|c| in_hand(&e, P0, c).unwrap());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    for _ in 0..8 {
        match e.pending().clone() {
            Pending::ChooseNumber { player, max, .. } => {
                assert_eq!(max, 3, "three cards beside it");
                e.apply(player, PlayerAction::ChooseNumber(2)).unwrap();
            }
            Pending::ChooseTargets { min, max, .. } => {
                assert_eq!((min, max), (2, 2));
                kit::aim(&mut e, &[bear], &[P1]);
            }
            Pending::ChooseCards { options, max, .. } => {
                let left = discards.iter().filter(|id| options.contains(id));
                let chosen: Vec<_> = left.copied().take(usize::from(max)).collect();
                kit::choose(&mut e, &chosen);
            }
            _ => break,
        }
    }
    kit::settle(&mut e);
    for gone in discards {
        assert_eq!(kit::zone_of(&e, gone), Zone::Graveyard);
    }
    assert!(in_hand(&e, P0, plains()).is_some(), "the third card stays");
    assert_eq!(kit::zone_of(&e, bear), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, giant), 0);
    assert_eq!(kit::life(&e, P1), 18);
}

/// Until rules revision 5 it was one card for one damage
/// (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_burns_for_one() {
    let mut e = kit::game_at(5, SEED, &[], &[], &[card(), forest(), swamp()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    for _ in 0..4 {
        match e.pending().clone() {
            Pending::ChooseTargets { max, .. } => {
                assert_eq!(max, 1);
                kit::aim(&mut e, &[], &[P1]);
            }
            Pending::ChooseCards { options, .. } => kit::choose(&mut e, &options[..1]),
            _ => break,
        }
    }
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 19);
    assert_eq!(kit::cards_in_hand(&e, P0), 1);
}
