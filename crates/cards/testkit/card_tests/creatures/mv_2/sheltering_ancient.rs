//! Sheltering Ancient: each upkeep it strengthens an opponent's creatures by
//! one counter more.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::counters::AGE;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4554ce06-4992-4689-8a40-558a1545b968")
}

/// Walks to the question of player 0's next upkeep and pays, or does not.
#[track_caller]
fn pay_or_not(e: &mut Engine<RegistryLookup>, pay: bool) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCastMode { .. }));
    let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, e.state().turn.active), (P0, P0));
    assert_eq!(options.len(), 2, "{options:?}");
    e.apply(P0, PlayerAction::ChooseMode(usize::from(!pay)))
        .unwrap();
}

/// "Cumulative upkeep—Put a +1/+1 counter on a creature an opponent controls."
#[test]
fn the_counters_may_go_on_different_creatures() {
    let (bears, ogre) = (index::GRIZZLY_BEARS, index::GRAY_OGRE);
    let mut e = kit::game_now(SEED, &[card(), bears], &[bears, ogre], &[], &[]);
    let ancient = kit::obj(&e, P0, card());
    let (one, two) = (kit::obj(&e, P1, bears), kit::obj(&e, P1, ogre));
    pay_or_not(&mut e, true);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!(
        (asked, options.len()),
        (P0, 2),
        "an opponent's creatures: {options:?}"
    );
    kit::choose(&mut e, &[one]);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, one, CounterKind::P1P1), 1);

    pay_or_not(&mut e, true);
    for creature in [one, two] {
        kit::card_choice(&mut e);
        kit::choose(&mut e, &[creature]);
    }
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, one, CounterKind::P1P1), 2);
    assert_eq!(counters_on(&e, two, CounterKind::P1P1), 1);
    assert_eq!(kit::zone_of(&e, ancient), Zone::Battlefield);
}

#[test]
fn without_a_creature_of_an_opponent_it_cannot_be_paid() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let ancient = kit::obj(&e, P0, card());
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, ancient), Zone::Graveyard);
}
