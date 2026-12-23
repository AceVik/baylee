//! Expropriate: every vote costs somebody something.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a69265b2-0e37-4d86-866e-e4a923233b4d")
}
use baylee_card_testkit::card_tests::aura_kit as ak;

/// Casts it with these two votes (0 time, 1 money), P0 voting first, and stops
/// with the last vote given.
fn vote(votes: [usize; 2]) -> (Engine<RegistryLookup>, ObjectId) {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(
        SEED,
        &[index::HILL_GIANT],
        &[bears, sol_ring()],
        &[card()],
        &[],
    );
    let spell = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 9)]);
    cast_with_floating(&mut e, P0, card());
    for (seat, answer) in [P0, P1].into_iter().zip(votes) {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        let Pending::ChooseCastMode { player, .. } = e.pending().clone() else {
            unreachable!()
        };
        assert_eq!(player, seat, "starting with you");
        e.apply(seat, PlayerAction::ChooseMode(answer)).unwrap();
    }
    (e, spell)
}

/// A money vote of the opponent's: you choose among what they own and keep it.
/// Your own time vote is one extra turn after this one.
#[test]
fn time_is_a_turn_and_money_a_permanent_of_the_voter() {
    let (mut e, spell) = vote([0, 1]);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let (chooser, mut offer) = kit::card_choice(&mut e);
    offer.sort_unstable();
    let mut theirs = vec![bears, kit::obj(&e, P1, sol_ring())];
    theirs.sort_unstable();
    assert_eq!((chooser, offer), (P0, theirs), "owned by the voter");
    kit::choose(&mut e, &[bears]);
    kit::settle(&mut e);
    assert_eq!(ak::controller_of(&e, bears), P0);
    assert_eq!(kit::zone_of(&e, spell), Zone::Exile);

    let turn = e.state().turn.number;
    pass_until(&mut e, |e| e.state().turn.number == turn + 1);
    assert_eq!(e.state().turn.active, P0, "the extra turn");
    pass_until(&mut e, |e| e.state().turn.number == turn + 2);
    assert_eq!(e.state().turn.active, P1, "one vote, one turn");
    assert_eq!(ak::controller_of(&e, bears), P0, "for good");
}

/// Two time votes are two turns, whoever voted.
#[test]
fn every_time_vote_is_a_turn_of_yours() {
    let (mut e, _) = vote([0, 0]);
    kit::settle(&mut e);
    let turn = e.state().turn.number;
    for (later, seat) in [(1, P0), (2, P0), (3, P1)] {
        pass_until(&mut e, |e| e.state().turn.number == turn + later);
        assert_eq!(e.state().turn.active, seat, "{later} turns later");
    }
}
