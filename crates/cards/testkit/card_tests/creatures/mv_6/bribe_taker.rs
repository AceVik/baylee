//! Bribe Taker, played: one question for each kind of counter, and all it takes arrives
//! together.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::{answer, counter_kind};
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("482889f4-6cf5-457f-9f52-a3f841e038b5")
}

/// Player 0 has an ogre with two shield counters and a stun counter, player 1 an angel
/// with a flying counter; the trigger is resolving.
fn board() -> Engine<RegistryLookup> {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[serra_angel()], &[card()], &[]);
    let ogre = kit::obj(&e, P0, gray_ogre());
    let angel = kit::obj(&e, P1, serra_angel());
    kit::set_counters(&mut e, ogre, CounterKind::Shield, 2);
    kit::set_counters(&mut e, ogre, CounterKind::Stun, 1);
    kit::set_counters(&mut e, angel, CounterKind::Flying, 1);
    kit::float(&mut e, P0, &[(ManaColor::Green, 6)]);
    cast_with_floating(&mut e, P0, card());
    kit::until_asked(&mut e);
    e
}

#[test]
fn each_kind_is_asked_about_once_and_answered_with_either_counter() {
    let mut e = board();
    answer(&mut e, P0, true);
    let taker = kit::obj(&e, P0, card());
    let offered = counter_kind(&mut e, P0, CounterKind::Shield);
    assert_eq!(offered.len(), 2, "that kind or a +1/+1 counter");
    assert!(offered.contains(&CounterKind::P1P1) && offered.contains(&CounterKind::Shield));
    assert_eq!(
        counters_on(&e, taker, CounterKind::Shield),
        0,
        "nothing lands before the end"
    );
    answer(&mut e, P0, true);
    counter_kind(&mut e, P0, CounterKind::P1P1);
    kit::settle(&mut e);
    assert_eq!(
        counters_on(&e, taker, CounterKind::Shield),
        1,
        "two there, one here"
    );
    assert_eq!(counters_on(&e, taker, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, taker, CounterKind::Stun), 0);
    assert_eq!(
        counters_on(&e, taker, CounterKind::Flying),
        0,
        "an opponent's kind"
    );
    assert_eq!(pt(&e, taker), (7, 7));
}

#[test]
fn each_of_them_may_be_declined_alone() {
    let mut e = board();
    answer(&mut e, P0, false);
    answer(&mut e, P0, true);
    counter_kind(&mut e, P0, CounterKind::P1P1);
    kit::settle(&mut e);
    let taker = kit::obj(&e, P0, card());
    assert_eq!(counters_on(&e, taker, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, taker, CounterKind::Shield), 0);
}

#[test]
fn counters_on_lands_and_artifacts_count_too() {
    let mut e = kit::game_now(SEED, &[index::SOL_RING], &[], &[card()], &[]);
    let ring = kit::obj(&e, P0, index::SOL_RING);
    kit::set_counters(&mut e, ring, CounterKind::Charge, 1);
    kit::float(&mut e, P0, &[(ManaColor::Green, 6)]);
    cast_with_floating(&mut e, P0, card());
    kit::until_asked(&mut e);
    answer(&mut e, P0, true);
    counter_kind(&mut e, P0, CounterKind::Charge);
    let taker = kit::obj(&e, P0, card());
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, taker, CounterKind::Charge), 1);
}

#[test]
fn without_counters_nothing_is_asked() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 6)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        assert!(
            !matches!(e.pending(), Pending::YesNo { .. }),
            "there is no kind"
        );
        stack_is_empty(e)
    });
    let taker = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, taker), (6, 6));
}
