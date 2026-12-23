//! Flesh Reaver: every wound it deals to the other side is dealt to its owner too.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a143fdfe-f1aa-4eab-8c81-8c72a4dc1695")
}

/// "Whenever this creature deals damage to a creature or opponent, this creature deals that much
/// damage to you."
#[test]
fn a_blocker_and_an_opponent_both_count() {
    for blocked in [true, false] {
        let giant = index::HILL_GIANT;
        let mut e = kit::game_now(SEED, &[card()], &[giant], &[], &[]);
        let reaver = kit::obj(&e, P0, card());
        let blocker = kit::obj(&e, P1, giant);
        kit::attack(&mut e, &[reaver]);
        let pair = [(blocker, reaver)];
        kit::block(&mut e, &pair[..usize::from(blocked)]);
        kit::through_combat(&mut e);
        assert_eq!(kit::life(&e, P0), 16, "blocked: {blocked}");
        assert_eq!(kit::life(&e, P1), if blocked { 20 } else { 16 });
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
