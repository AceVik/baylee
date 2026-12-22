//! `cards/creatures/mv_4/osgood_operation_double.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// "When you cast this spell, create a token that's a copy of it, except it
/// isn't legendary." The token is made while the spell is still on the
/// stack, and the legend rule leaves both.
#[test]
fn the_cast_makes_a_nonlegendary_token_that_lives_beside_the_card() {
    let osgood = index::OSGOOD_OPERATION_DOUBLE;
    let mut e = kit::game_now(SEED, &[], &[], &[osgood], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    let card = in_hand(&e, P0, osgood).unwrap();
    cast_with_floating(&mut e, P0, osgood);
    pass_until(&mut e, |e| {
        e.state().zones.list(ZoneLocation::Stack).len() == 1
    });
    assert_eq!(kit::zone_of(&e, card), Zone::Stack);
    let token = |e: &Engine<RegistryLookup>| {
        let mine: Vec<ObjectId> = e
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter(|id| {
                *id != card
                    && e.state().object(*id).is_some_and(|o| {
                        o.characteristics().types.contains(TypeSet::CREATURE) && o.controller == P0
                    })
            })
            .collect();
        assert_eq!(mine.len(), 1, "one token");
        mine[0]
    };
    let copy = token(&e);
    kit::settle(&mut e);
    assert_eq!(token(&e), copy);
    assert_eq!(kit::zone_of(&e, card), Zone::Battlefield);
    let legendary = |id| {
        e.state()
            .object(id)
            .unwrap()
            .characteristics()
            .supertypes
            .contains(SupertypeSet::LEGENDARY)
    };
    assert!(legendary(card));
    assert!(!legendary(copy));
    assert_eq!(pt(&e, copy), (2, 2));
    // A spell cast from hand is no paradox, so nobody investigated.
    assert_eq!(e.state().zones.list(ZoneLocation::Battlefield).len(), 2);
}
