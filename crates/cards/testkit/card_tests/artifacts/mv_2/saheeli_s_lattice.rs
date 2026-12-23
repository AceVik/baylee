//! Saheeli's Lattice, played: the discard for two cards, and the Raptor as big as what went into it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("ef8df503-6160-4e40-a689-49e97fd56cd0")
}

fn power_and_toughness(e: &Engine<RegistryLookup>, id: ObjectId) -> (Option<i16>, Option<i16>) {
    let c = e.state().object(id).expect("it is there").characteristics();
    (c.power, c.toughness)
}

#[test]
fn a_discarded_card_draws_two_and_none_draws_none() {
    for discards in [true, false] {
        let mut e = kit::game_now(SEED, &[], &[], &[card(), forest()], &[]);
        kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        cast_with_floating(&mut e, P0, card());
        assert_eq!(kit::until_asked(&mut e), P0);
        kit::yes_no(&mut e, discards);
        if let Pending::ChooseCards { options, .. } = e.pending().clone() {
            kit::choose(&mut e, &options[..1]);
        }
        kit::settle(&mut e);
        let graveyard = e.state().zones.list(ZoneLocation::Graveyard(P0)).len();
        assert_eq!(
            (kit::cards_in_hand(&e, P0), graveyard),
            if discards { (2, 1) } else { (1, 0) }
        );
    }
}

/// A Dinosaur from the battlefield and one from the graveyard: 6 and 3.
#[test]
fn the_raptor_has_the_total_power_of_the_exiled_dinosaurs() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::COLOSSAL_DREADMAW, index::GRIZZLY_BEARS],
        &[index::COLOSSAL_DREADMAW],
        &[index::RAPTOR_COMPANION],
        &[],
    );
    let lattice = kit::obj(&e, P0, card());
    let dreadmaw = kit::obj(&e, P0, index::COLOSSAL_DREADMAW);
    let companion = kit::into_graveyard(&mut e, P0, index::RAPTOR_COMPANION);
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    activate(&mut e, P0, card(), 1);
    let (_, mut offer) = kit::card_choice(&mut e);
    offer.sort_unstable();
    let mut own = vec![dreadmaw, companion];
    own.sort_unstable();
    assert_eq!(offer, own, "your Dinosaurs only, and no Bears");
    kit::choose(&mut e, &[dreadmaw, companion]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, dreadmaw), Zone::Exile);
    assert_eq!(kit::zone_of(&e, companion), Zone::Exile);
    assert_eq!(e.state().object(lattice).unwrap().face_index, 1);
    assert_eq!(power_and_toughness(&e, lattice), (Some(9), Some(4)));
    // One of the cards leaves exile, and its power leaves with it.
    e.dev_state_mut(P0)
        .unwrap()
        .move_object(
            dreadmaw,
            ZoneLocation::Graveyard(P0),
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Setup,
        )
        .unwrap();
    e.refresh_offer();
    assert_eq!(power_and_toughness(&e, lattice), (Some(3), Some(4)));
}

/// "Craft only as a sorcery", and with nothing to craft it is not offered.
#[test]
fn it_is_crafted_only_as_a_sorcery_and_only_with_a_dinosaur() {
    let mut e = kit::game_now(SEED, &[card(), index::COLOSSAL_DREADMAW], &[], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    assert!(kit::offered(&e, card(), P0, 1));
    kit::to_step(&mut e, P0, baylee_engine::turn::Step::Upkeep);
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    assert!(!kit::offered(&e, card(), P0, 1));
    let mut e = kit::game_now(SEED, &[card(), index::GRIZZLY_BEARS], &[], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    assert!(!kit::offered(&e, card(), P0, 1));
}
