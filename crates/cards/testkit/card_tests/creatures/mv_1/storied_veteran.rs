//! Storied Veteran: the second life ends in exile.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const VETERAN: CardIndex = index::STORIED_VETERAN;

fn finality(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    e.state()
        .object(id)
        .unwrap()
        .counters
        .get(counters::FINALITY)
}

/// "You may cast this card from your graveyard. If you do, it enters with a
/// finality counter on it", and with that one it is exiled as it dies
/// (CR 122.1h).
#[test]
fn from_the_graveyard_it_comes_once_more() {
    let murder = index::MURDER;
    let mut e = kit::game_now(SEED, &[], &[], &[VETERAN, murder, murder], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, VETERAN);
    kit::settle(&mut e);
    let veteran = kit::obj(&e, P0, VETERAN);
    assert_eq!(finality(&e, veteran), 0);
    let kill = |e: &mut Engine<RegistryLookup>| {
        let veteran = kit::obj(e, P0, VETERAN);
        kit::float(e, P0, &[(ManaColor::Black, 3)]);
        cast_with_floating(e, P0, murder);
        kit::aim(e, &[veteran], &[]);
        kit::settle(e);
        veteran
    };
    let dead = kill(&mut e);
    assert_eq!(kit::zone_of(&e, dead), Zone::Graveyard);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    e.apply(P0, PlayerAction::CastSpell { card: dead }).unwrap();
    kit::settle(&mut e);
    let veteran = kit::obj(&e, P0, VETERAN);
    assert_eq!(finality(&e, veteran), 1);
    let dead = kill(&mut e);
    assert_eq!(kit::zone_of(&e, dead), Zone::Exile);
}

/// "This creature can't block."
#[test]
fn it_cannot_block() {
    let ogre = gray_ogre();
    let theirs = [VETERAN, index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &[ogre], &theirs, &[], &[]);
    let [ogre, veteran] = [(P0, ogre), (P1, VETERAN)].map(|(seat, card)| kit::obj(&e, seat, card));
    let offer = kit::attack(&mut e, &[ogre]);
    assert!(!kit::may_block(&offer, veteran, ogre));
}
