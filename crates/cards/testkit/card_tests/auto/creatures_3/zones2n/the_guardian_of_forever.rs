//! The Guardian of Forever (TRC), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// The place of the ability on the card.
const RETURN: u32 = 0;

/// Pays for the ability with `creature`.
fn give_up(e: &mut Engine<RegistryLookup>, creature: ObjectId) {
    kit::only_mana(e, lk::P0, &[(ManaColor::Colorless, 4)]);
    activate(e, lk::P0, index::THE_GUARDIAN_OF_FOREVER, RETURN);
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        lk::choose(e, &[creature]);
    }
    lk::settle(e);
    assert_eq!(lk::zone_of(e, creature), Zone::Graveyard);
}

/// "{4}, Sacrifice another nontoken creature: Return that card to the
/// battlefield under its owner's control at the beginning of the next end
/// step."
#[test]
fn the_guardian_returns_the_creature_to_its_owner_at_the_next_end_step() {
    for stolen in [false, true] {
        let bears = &[index::THE_GUARDIAN_OF_FOREVER, index::GRIZZLY_BEARS][..];
        let (mine, theirs) = if stolen {
            (&bears[..1], &bears[1..])
        } else {
            (bears, &[][..])
        };
        let mut e = kit::table_now(SEED, &[(mine, &[index::THREATEN]), (theirs, &[])]);
        let owner = if stolen { lk::P1 } else { lk::P0 };
        let bears = lk::obj(&e, owner, index::GRIZZLY_BEARS);
        if stolen {
            lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
            lk::cast_at(&mut e, lk::P0, index::THREATEN, &[bears], &[]);
        }
        give_up(&mut e, bears);
        pass_until(&mut e, |e| e.state().turn.step == Step::End);
        assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard, "not before it");
        lk::settle(&mut e);
        pass_until(&mut e, |e| e.state().turn.active == lk::P1);
        let back = e.state().object(bears).expect("object exists");
        assert_eq!((back.zone, back.controller), (Zone::Battlefield, owner));
    }
}

/// A card that left the graveyard meanwhile is another object (CR 400.7).
#[test]
fn the_guardian_does_not_find_a_card_that_left_the_graveyard() {
    let board = [index::THE_GUARDIAN_OF_FOREVER, index::GRIZZLY_BEARS];
    let mut e = kit::table_now(SEED, &[(&board, &[]), (&[], &[])]);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    give_up(&mut e, bears);
    for zone in [ZoneLocation::Exile(lk::P0), ZoneLocation::Graveyard(lk::P0)] {
        e.dev_state_mut(lk::P0)
            .expect("the harness may set up")
            .move_object(
                bears,
                zone,
                baylee_engine::zone::ZonePosition::Top,
                baylee_engine::event::Cause::Effect,
            )
            .expect("the card moves");
    }
    e.refresh_offer();
    pass_until(&mut e, |e| e.state().turn.active == lk::P1);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
}

/// "Another nontoken creature": not itself, and no token. "Defender."
#[test]
fn the_guardian_takes_neither_itself_nor_a_token() {
    let mut e = kit::table_now(
        SEED,
        &[
            (&[index::THE_GUARDIAN_OF_FOREVER], &[index::RAISE_THE_ALARM]),
            (&[], &[]),
        ],
    );
    let guardian = lk::obj(&e, lk::P0, index::THE_GUARDIAN_OF_FOREVER);
    assert!(keywords(&e, guardian).contains(KeywordSet::DEFENDER));
    kit::cast_rich(&mut e, lk::P0, index::RAISE_THE_ALARM);
    lk::settle(&mut e);
    assert_eq!(tokens_of(&e, lk::P0).len(), 2);
    assert!(!lk::offered(
        &e,
        index::THE_GUARDIAN_OF_FOREVER,
        lk::P0,
        RETURN
    ));
}
