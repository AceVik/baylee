//! Sail into the West: the council returns or embarks.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0a8956d0-bd37-4305-8443-4df043796f6e")
}

/// Three cards of mine and one of theirs in the graveyards, one Forest left in
/// each hand; it resolves and both have voted.
fn sail(votes: [usize; 2]) -> Engine<RegistryLookup> {
    let mine = [
        index::GRIZZLY_BEARS,
        index::LIGHTNING_BOLT,
        index::GRAY_OGRE,
    ];
    let hand = [card(), mine[0], mine[1], mine[2], forest()];
    let theirs = [index::HILL_GIANT, forest()];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &theirs);
    for dead in mine {
        kit::into_graveyard(&mut e, P0, dead);
    }
    kit::into_graveyard(&mut e, P1, theirs[0]);
    let mana = [(ManaColor::Green, 3), (ManaColor::Blue, 1)];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    for (voter, vote) in [(P0, votes[0]), (P1, votes[1])] {
        assert_eq!(e.pending().asked(), Some(voter), "starting with you");
        e.apply(voter, PlayerAction::ChooseMode(vote)).unwrap();
    }
    e
}

/// "If return gets more votes, each player returns up to two cards from their
/// graveyard to their hand, then you exile Sail into the West."
#[test]
fn return_brings_back_up_to_two_cards_each() {
    let mut e = sail([0, 0]);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, options.len()), (P0, 3));
    let Pending::ChooseCards { max, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!(*max, 2, "up to two");
    kit::choose(&mut e, &options[..2]);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, options.len()), (P1, 1), "from their own graveyard");
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        1,
        "nothing before all have chosen"
    );
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), 3);
    assert_eq!(kit::cards_in_hand(&e, P1), 1);
    let exile = e.state().zones.list(ZoneLocation::Exile(P0));
    assert_eq!(exile.len(), 1, "the Sail itself");
}

/// "If embark gets more votes or the vote is tied, each player may discard
/// their hand and draw seven cards."
#[test]
fn a_tie_embarks_and_each_player_decides() {
    for mine in [true, false] {
        let mut e = sail([0, 1]);
        for (player, yes) in [(P0, mine), (P1, true)] {
            assert_eq!(kit::until_asked(&mut e), player);
            kit::yes_no(&mut e, yes);
        }
        kit::settle(&mut e);
        let hands = [P0, P1].map(|player| kit::cards_in_hand(&e, player));
        assert_eq!(hands, [if mine { 7 } else { 1 }, 7]);
        let dead = e.state().zones.list(ZoneLocation::Graveyard(P1)).len();
        assert_eq!(dead, 2, "the Giant and the Forest from the hand");
        assert!(in_graveyard(&e, P0, card()).is_some(), "it is not exiled");
    }
}
