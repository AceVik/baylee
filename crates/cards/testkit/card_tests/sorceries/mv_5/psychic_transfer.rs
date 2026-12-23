//! Psychic Transfer: five apart is close enough, six is not.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5554d422-6513-4c7e-866d-9d5f0403fc80")
}

/// "If the difference between your life total and target player's life total is 5 or less, exchange
/// life totals with that player."
#[test]
fn totals_within_five_change_places() {
    for (mine, theirs, changes) in [
        (10, 15, true),
        (15, 10, true),
        (10, 16, false),
        (16, 10, false),
    ] {
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
        let state = e.dev_state_mut(P0).unwrap();
        state.players[0].life = mine;
        state.players[1].life = theirs;
        kit::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
        cast_with_floating(&mut e, P0, card());
        kit::aim_player(&mut e, P1);
        kit::settle(&mut e);
        let after = (kit::life(&e, P0), kit::life(&e, P1));
        assert_eq!(after == (theirs, mine), changes);
        assert_eq!(after == (mine, theirs), !changes);
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
