//! `venerable_warsinger.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The damage it dealt measures the card that returns. Below rules revision 10
/// only a card with mana value 0 was found.
#[test]
fn the_damage_measures_what_returns() {
    let singer = card_index("e286d1aa-bb74-4568-98b5-a693ac7a369d");
    for (revision, found) in [(9, false), (10, true)] {
        let hand = [index::GRIZZLY_BEARS, index::HILL_GIANT];
        let mut e = lk::game_at(revision, SEED, &[singer], &[], &hand, &[]);
        let bears = lk::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
        lk::into_graveyard(&mut e, P0, index::HILL_GIANT);
        let attacker = lk::obj(&e, P0, singer);
        lk::attack(&mut e, &[attacker]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. }) || e.state().turn.active == P1
        });
        let offered = match e.pending() {
            Pending::ChooseTargets { options, .. } => options.clone(),
            _ => vec![],
        };
        let expected: &[ObjectId] = if found { &[bears] } else { &[] };
        assert_eq!(offered, expected, "revision {revision}");
    }
}
