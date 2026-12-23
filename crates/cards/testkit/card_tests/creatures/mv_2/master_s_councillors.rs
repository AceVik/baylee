//! Master's Councillors: stronger for every full graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const COUNCILLORS: CardIndex = index::MASTER_S_COUNCILLORS;

fn size(e: &Engine<RegistryLookup>) -> (Option<i16>, Option<i16>) {
    let it = e.state().object(kit::obj(e, P0, COUNCILLORS)).unwrap();
    let c = it.characteristics();
    assert!(c.keywords.contains(KeywordSet::VIGILANCE));
    (c.power, c.toughness)
}

/// "This creature gets +2/+0 for each graveyard with seven or more cards in
/// it": seven and not six, either player's, and an eighth card adds nothing.
#[test]
fn full_graveyards_are_counted() {
    let forest = index::FOREST;
    let mut e = kit::game_now(SEED, &[COUNCILLORS], &[], &[forest; 7], &[forest; 7]);
    assert_eq!(size(&e), (Some(1), Some(3)));
    for (seat, before, after) in [(P0, 1, 3), (P1, 3, 5)] {
        let bury = |e: &mut Engine<RegistryLookup>| {
            kit::into_graveyard(e, seat, forest);
            e.dev_state_mut(seat).unwrap().refresh_characteristics();
        };
        for _ in 0..6 {
            bury(&mut e);
        }
        assert_eq!(size(&e), (Some(before), Some(3)), "six cards");
        bury(&mut e);
        assert_eq!(size(&e), (Some(after), Some(3)), "seven cards");
    }
}

/// "Whenever you draw your second card each turn, target player mills three
/// cards": once for two cards, and the graveyard grows under it.
#[test]
fn the_second_card_mills_three() {
    let forest = index::FOREST;
    let hand = [forest, forest, forest, forest];
    let mut e = kit::game_now(
        SEED,
        &[COUNCILLORS],
        &[],
        &[index::DIVINATION, index::DIVINATION],
        &hand,
    );
    for _ in hand {
        kit::into_graveyard(&mut e, P1, forest);
    }
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, index::DIVINATION);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    let theirs = |e: &Engine<RegistryLookup>| {
        let graveyard = ZoneLocation::Graveyard(P1);
        e.state().zones.list(graveyard).len()
    };
    assert_eq!((theirs(&e), size(&e)), (7, (Some(3), Some(3))));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, index::DIVINATION, &[], &[]);
    assert_eq!(theirs(&e), 7, "the third and the fourth card do nothing");
}

/// The size follows a seventh card that no effect puts there: one discarded
/// to pay a cost, while the ability is still on the stack, and a creature
/// that dies of its damage (CR 611.3a, 704.5g).
#[test]
fn a_cost_and_a_death_fill_it_as_well() {
    let forest = index::FOREST;
    let board = [COUNCILLORS, index::WILD_MONGREL];
    let mut e = kit::game_now(SEED, &board, &[], &[forest; 7], &[]);
    for _ in 0..6 {
        kit::into_graveyard(&mut e, P0, forest);
    }
    assert_eq!(size(&e).0, Some(1), "six cards");
    activate(&mut e, P0, index::WILD_MONGREL, 0);
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        let (_, options) = kit::card_choice(&mut e);
        kit::choose(&mut e, &options);
    }
    assert!(!stack_is_empty(&e), "paid and not resolved");
    assert_eq!(size(&e).0, Some(3), "the seventh is the cost");

    let board = [COUNCILLORS, index::GRIZZLY_BEARS];
    let hand = [
        forest,
        forest,
        forest,
        forest,
        forest,
        index::LIGHTNING_BOLT,
    ];
    let mut e = kit::game_now(SEED, &board, &[], &hand, &[]);
    for _ in 0..5 {
        kit::into_graveyard(&mut e, P0, forest);
    }
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[bears], &[]);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(
        size(&e).0,
        Some(3),
        "the sixth is the spell, then the Bears"
    );
}
