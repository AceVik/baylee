//! Foot Chopper: a Ninja that may jump for its power in cards.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const CHOPPER: CardIndex = index::FOOT_CHOPPER;

/// A Ninja made of the card carries it and has dealt combat damage with two
/// +1/+1 counters on it. The question whether to sacrifice it is open.
#[track_caller]
fn hit() -> (Engine<RegistryLookup>, ObjectId, usize) {
    let mut e = kit::game_now(SEED, &[], &[], &[CHOPPER], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    kit::cast_at(&mut e, P0, CHOPPER, &[], &[]);
    let chopper = kit::obj(&e, P0, CHOPPER);
    let ninja = e
        .state()
        .object(chopper)
        .unwrap()
        .attached_to
        .expect("it is carried");
    assert_eq!(pt(&e, ninja), (1, 1));
    assert!(keywords(&e, ninja).contains(KeywordSet::FLYING));
    kit::set_counters(&mut e, ninja, CounterKind::P1P1, 2);
    kit::next_main(&mut e, P1);
    kit::next_main(&mut e, P0);
    let hand = kit::cards_in_hand(&e, P0);
    kit::attack(&mut e, &[ninja]);
    assert_eq!(kit::until_asked(&mut e), P0);
    assert_eq!(kit::life(&e, P1), 17);
    (e, ninja, hand)
}

/// "You may sacrifice it. If you do, draw cards equal to its power": the power
/// it had on the battlefield.
#[test]
fn the_power_of_the_sacrificed_creature_is_drawn() {
    let (mut e, ninja, hand) = hit();
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert!(e.state().object(ninja).is_none());
    assert_eq!(kit::cards_in_hand(&e, P0), hand + 3);
}

/// Without the sacrifice nothing is drawn.
#[test]
fn it_may_stay_and_nothing_is_drawn() {
    let (mut e, ninja, hand) = hit();
    kit::yes_no(&mut e, false);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), hand);
    assert!(e.state().object(ninja).is_some());
}
