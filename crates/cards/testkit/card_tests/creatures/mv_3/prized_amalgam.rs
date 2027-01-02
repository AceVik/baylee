//! `prized_amalgam.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "If it entered from your graveyard": not from an opponent's, and the
/// Amalgam follows at the next end step, tapped.
#[test]
fn it_follows_a_creature_out_of_your_graveyard() {
    let amalgam = card_index("8499b3ec-9a61-47a4-a880-e8230b41c81b");
    let (bears, reanimate) = (index::GRIZZLY_BEARS, index::REANIMATE);
    for (seat, follows) in [(P0, true), (P1, false)] {
        let mut e = lk::game_now(SEED, &[], &[], &[reanimate, amalgam, bears], &[bears]);
        let id = lk::into_graveyard(&mut e, P0, amalgam);
        let dead = lk::into_graveyard(&mut e, seat, bears);
        lk::float(&mut e, P0, &[(ManaColor::Black, 1)]);
        lk::cast_at(&mut e, P0, reanimate, &[dead], &[]);
        assert_eq!(lk::zone_of(&e, id), Zone::Graveyard);
        lk::to_step(&mut e, P0, Step::End);
        lk::settle(&mut e);
        let back = lk::zone_of(&e, id) == Zone::Battlefield;
        assert_eq!(back, follows);
        assert!(!back || lk::tapped(&e, id));
    }
}
