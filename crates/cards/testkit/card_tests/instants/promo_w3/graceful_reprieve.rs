//! `cards/instants/mv_2/graceful_reprieve.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "76cef1af-ff7e-4eab-9be6-81ba6049d222"
fn graceful_reprieve() -> CardIndex {
    card_index("76cef1af-ff7e-4eab-9be6-81ba6049d222")
}

/// Graceful Reprieve (`{1}{W}`): returns target creature to the battlefield
/// under its owner's control if it dies this turn, but does not trigger if the
/// creature dies on a later turn.
#[test]
fn graceful_reprieve_returns_creature_dying_this_turn_but_expires_at_eot() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[],
        &[graceful_reprieve(), graceful_reprieve(), index::SHOCK],
        &[index::SHOCK],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let bears_before = identity(&engine, bears);

    // Cast Graceful Reprieve on both creatures this turn.
    lk::float(&mut engine, P0, &[(ManaColor::White, 4)]);
    lk::cast_at(&mut engine, P0, graceful_reprieve(), &[bears], &[]);
    lk::cast_at(&mut engine, P0, graceful_reprieve(), &[lions], &[]);

    // Kill Grizzly Bears this turn -> returns as a fresh battlefield object.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[bears], &[]);
    let returned = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    assert_ne!(
        identity(&engine, returned),
        bears_before,
        "returned Grizzly Bears is a new object after dying and returning"
    );

    // Advance to P1's turn -> Reprieve on Savannah Lions expired; Shock kills it.
    reach_their_main_phase(&mut engine, P1);
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P1, index::SHOCK, &[lions], &[]);
    assert!(on_battlefield(&engine, P0, index::SAVANNAH_LIONS).is_none());
    assert!(in_graveyard(&engine, P0, index::SAVANNAH_LIONS).is_some());
}
