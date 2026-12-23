//! Plague Nurse: toxic 2, and one more for each other creature of its
//! controller that has toxic already.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("af7abd22-3134-4872-bbe2-0ad84742d9e5")
}

/// The Rat King has toxic 1 and gives it to the Typhoid Rats; the Bears have
/// none, and the Nurse is no other creature.
#[test]
fn every_other_toxic_creature_gets_one_more() {
    let own = [
        card(),
        index::KARUMONIX_THE_RAT_KING,
        index::TYPHOID_RATS,
        index::GRIZZLY_BEARS,
    ];
    let mut e = kit::game_now(SEED, &own, &[], &[], &[]);
    let attackers = own.map(|card| kit::obj(&e, P0, card));
    kit::float(&mut e, P0, &[(ManaColor::Green, 6)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert!(!kit::offered(&e, card(), P0, 1), "once each turn");
    kit::attack(&mut e, &attackers);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 11);
    // The Nurse 2, the Rat King and the Rats 1 + 1 each.
    assert_eq!(e.state().players[1].poison, 6);
}
