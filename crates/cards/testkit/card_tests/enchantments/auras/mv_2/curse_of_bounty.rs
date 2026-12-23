//! Curse of Bounty, played: you are paid, and so is an opponent who attacks that player.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as kit, seats_kit as seats};
use baylee_core::generated::index;
use kit::{P0, P1};
use seats::P2;

fn card() -> CardIndex {
    card_index("b6689782-08d8-48e1-a05d-cd040dfe85bc")
}

#[test]
fn the_nonland_permanents_of_both_untap() {
    let (mut e, bears) = seats::cursed_and_attacked(
        card(),
        &[(ManaColor::Green, 2)],
        [
            &[gray_ogre(), forest()],
            &[gray_ogre()],
            &[gray_ogre(), forest()],
        ],
        &[],
    );
    let of = |e: &Engine<RegistryLookup>, seat, card| kit::obj(e, seat, card);
    let state = e.dev_state_mut(P0).unwrap();
    let all: Vec<ObjectId> = state.battlefield_seen().collect();
    for id in all {
        state.object_mut(id).unwrap().status.insert(Status::TAPPED);
    }
    kit::settle(&mut e);
    for (seat, untapped) in [(P0, true), (P1, false), (P2, true)] {
        let ogre = of(&e, seat, gray_ogre());
        assert_eq!(!kit::tapped(&e, ogre), untapped, "{seat:?}");
    }
    assert!(!kit::tapped(&e, bears), "the attacker as well");
    for seat in [P0, P2] {
        let land = of(&e, seat, forest());
        assert!(kit::tapped(&e, land), "lands stay tapped");
    }
}

#[test]
fn an_opponent_who_only_watches_untaps_nothing() {
    let mut e = seats::table(
        SEED,
        &[
            (&[index::GRIZZLY_BEARS, gray_ogre()], &[card()]),
            (&[], &[]),
            (&[gray_ogre()], &[]),
        ],
    );
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    let (mine, theirs) = (kit::obj(&e, P0, gray_ogre()), kit::obj(&e, P2, gray_ogre()));
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    seats::attack(&mut e, &[(bears, Defender::Player(P1))]);
    let state = e.dev_state_mut(P0).unwrap();
    for id in [mine, theirs] {
        state.object_mut(id).unwrap().status.insert(Status::TAPPED);
    }
    kit::settle(&mut e);
    assert!(!kit::tapped(&e, mine));
    assert!(kit::tapped(&e, theirs));
}
