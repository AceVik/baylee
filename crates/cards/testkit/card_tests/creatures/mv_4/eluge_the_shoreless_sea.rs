//! Eluge, the Shoreless Sea: floods a land for as long as the counter is
//! there, counts Islands, and cuts the first instant or sorcery of each turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("027989e7-20c4-4773-b6b4-20337cc5fe8c")
}

#[test]
fn a_flooded_land_is_an_island_while_the_counter_stays() {
    let own = [index::MOUNTAIN, index::ISLAND];
    let mut e = kit::game_now(SEED, &own, &[], &[card()], &[]);
    let mountain = kit::obj(&e, P0, index::MOUNTAIN);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::aim(&mut e, &[mountain], &[]);
    kit::settle(&mut e);
    let eluge = kit::obj(&e, P0, card());
    assert_eq!(
        counters_on(&e, mountain, baylee_cards_dsl::counters::FLOOD),
        1
    );
    assert_eq!(pt(&e, eluge), (2, 2), "the Mountain is an Island too");
    kit::set_counters(&mut e, mountain, baylee_cards_dsl::counters::FLOOD, 0);
    assert_eq!(pt(&e, eluge), (1, 1));
}

/// One flooded land: {U} off the first instant or sorcery of the turn, {1} off
/// one with no blue in its cost, and nothing off the second.
#[test]
fn the_first_instant_or_sorcery_each_turn_costs_less() {
    let own = [card(), index::MOUNTAIN, index::GRIZZLY_BEARS];
    let hand = [index::UNSUMMON, index::TITANIC_GROWTH, index::UNSUMMON];
    let mut e = kit::game_now(SEED, &own, &[], &hand, &[]);
    let mountain = kit::obj(&e, P0, index::MOUNTAIN);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    assert!(
        !kit::castable(&e, P0, index::UNSUMMON),
        "no land is flooded"
    );
    kit::set_counters(&mut e, mountain, baylee_cards_dsl::counters::FLOOD, 1);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(kit::castable(&e, P0, index::UNSUMMON), "it costs nothing");
    kit::cast_at(&mut e, P0, index::TITANIC_GROWTH, &[bears], &[]);
    assert_eq!(pt(&e, bears), (6, 6), "{1} less, for one green mana");
    assert!(
        !kit::castable(&e, P0, index::UNSUMMON),
        "the second costs {U}"
    );
}
