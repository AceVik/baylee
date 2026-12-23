//! The Ever-Changing 'Dane: whoever it eats, it becomes, and it can still
//! eat.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("bda0468f-1c72-4d3d-ad94-15d446c75313")
}

/// Pays with this creature and lets the ability resolve.
#[track_caller]
fn eat(e: &mut Engine<RegistryLookup>, dane: ObjectId, meal: ObjectId) {
    kit::float(e, P0, &[(ManaColor::Black, 1)]);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority was expected, got {:?}", e.pending());
    };
    let (source, ability_index) = *legal
        .abilities
        .iter()
        .find(|(id, _)| *id == dane)
        .expect("it has the ability");
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        },
    )
    .unwrap();
    kit::drive(e, &[meal], true, 0);
    kit::settle(e);
    assert_eq!(kit::zone_of(e, meal), Zone::Graveyard);
}

/// "{1}, Sacrifice another creature: The Ever-Changing 'Dane becomes a copy of
/// the sacrificed creature, except it has this ability." The copy is of what is
/// printed on it, not of its counters.
#[test]
fn it_becomes_each_creature_it_eats_and_keeps_its_hunger() {
    let (ogre, angel) = (index::GRAY_OGRE, index::SERRA_ANGEL);
    let mut e = kit::game_now(SEED, &[card(), ogre, angel], &[], &[], &[]);
    let dane = kit::obj(&e, P0, card());
    let meals = [kit::obj(&e, P0, angel), kit::obj(&e, P0, ogre)];
    kit::set_counters(&mut e, meals[0], CounterKind::P1P1, 2);
    eat(&mut e, dane, meals[0]);
    assert_eq!(pt(&e, dane), (4, 4));
    assert!(keywords(&e, dane).contains(KeywordSet::FLYING));
    eat(&mut e, dane, meals[1]);
    assert_eq!(pt(&e, dane), (2, 2));
    assert!(!keywords(&e, dane).contains(KeywordSet::FLYING));
}
