//! Winter, Misanthropic Guide: two cards for everybody, and an opponent who
//! may keep fewer the more card types lie in my graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5a9baafb-bffd-4e28-bbe1-b4154cd86bf3")
}

/// Winter is mine from the start; `mine` go into my graveyard, and it is the
/// first main phase of my first turn.
fn winter(mine: &[CardIndex]) -> Engine<RegistryLookup> {
    let spare = [index::GRIZZLY_BEARS; 3];
    let mut e = kit::game_now(SEED, &[card()], &[], mine, &spare);
    for &dead in mine {
        kit::into_graveyard(&mut e, P0, dead);
    }
    e
}

/// The opponent's own turn, in which they draw one card: how many cards they
/// have to discard at its end, and how many they hold then.
fn at_their_cleanup(mut e: Engine<RegistryLookup>) -> (u8, usize) {
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::DiscardChoice { .. })
            || (e.state().turn.active == P0 && e.state().turn.number > 2)
    });
    match e.pending() {
        Pending::DiscardChoice { player, count } => {
            assert_eq!(*player, P1);
            (*count, kit::cards_in_hand(&e, P1))
        }
        _ => (0, 0),
    }
}

/// "At the beginning of your upkeep, each player draws two cards."
#[test]
fn each_player_draws_two_in_my_upkeep_only() {
    let mut e = winter(&[]);
    assert_eq!(kit::cards_in_hand(&e, P1), 3 + 2);
    reach_their_main_phase(&mut e, P1);
    assert_eq!(kit::cards_in_hand(&e, P1), 6, "their draw step, no upkeep");
}

/// "Delirium — As long as there are four or more card types among cards in
/// your graveyard, each opponent's maximum hand size is equal to seven minus
/// the number of those card types." Six cards: with three types they keep
/// them all, with four they keep three, with five two.
#[test]
fn an_opponent_keeps_seven_minus_the_card_types() {
    let types = [
        index::GRIZZLY_BEARS,
        index::LIGHTNING_BOLT,
        index::SOL_RING,
        forest(),
        index::HOLY_STRENGTH,
    ];
    assert_eq!(at_their_cleanup(winter(&types[..3])), (0, 0));
    assert_eq!(at_their_cleanup(winter(&types[..4])), (3, 6));
    assert_eq!(at_their_cleanup(winter(&types)), (4, 6));
}
