//! Flame Burst: two damage, and one more for each copy in any graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("37e44e1c-481d-4f5d-b76b-036f40e9124e")
}

/// "X is 2 plus the number of cards named Flame Burst in all graveyards."
#[test]
fn it_counts_the_copies_in_every_graveyard_and_not_itself() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), card()], &[card()]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 18, "none in a graveyard yet");
    kit::into_graveyard(&mut e, P1, card());
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 14, "one in each player's graveyard");
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
