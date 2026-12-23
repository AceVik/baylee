//! `cards/creatures/mv_3/urza_lord_protector.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

/// Activates the loyalty ability `ability_index` of `walker`, if it is offered.
fn loyalty(e: &mut Engine<RegistryLookup>, walker: ObjectId, ability_index: u32) -> bool {
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    if !legal.abilities.contains(&(walker, ability_index)) {
        return false;
    }
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: walker,
            ability_index,
        },
    )
    .expect("the ability is offered");
    kit::settle(e);
    true
}

/// "{7}: If you both own and control Urza, Lord Protector and an artifact named
/// The Mightstone and Weakstone, exile them, then meld them into Urza,
/// Planeswalker." His loyalty abilities may be activated twice each turn: 0
/// makes two Soldiers, +2 gives 2 life, and a third one is not offered.
#[test]
fn urza_melds_with_the_stones_and_acts_twice_a_turn() {
    let urza = index::URZA_LORD_PROTECTOR;
    let board = [urza, index::THE_MIGHTSTONE_AND_WEAKSTONE];
    let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 7)]);
    kit::use_ability(&mut e, P0, urza, 1, &[], &[]);

    let battlefield = e.state().zones.list(ZoneLocation::Battlefield).clone();
    let [melded] = battlefield[..] else {
        panic!("the melded Urza alone, got {battlefield:?}");
    };
    assert!(types(&e, melded).contains(TypeSet::PLANESWALKER));
    assert_eq!(counters_on(&e, melded, CounterKind::Loyalty), 7);

    assert!(loyalty(&mut e, melded, 3), "0: two Soldiers");
    let board = e.state().zones.list(ZoneLocation::Battlefield);
    assert_eq!(board.len(), 3);
    assert!(loyalty(&mut e, melded, 1), "a second time this turn");
    assert_eq!(counters_on(&e, melded, CounterKind::Loyalty), 9);
    assert_eq!(kit::life(&e, P0), 22);
    assert!(!loyalty(&mut e, melded, 1), "and not a third");
}
