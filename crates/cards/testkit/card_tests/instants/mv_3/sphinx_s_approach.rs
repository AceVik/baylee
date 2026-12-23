//! Sphinx's Approach: the fifth one calls a Sphinx.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const APPROACH: CardIndex = index::SPHINX_S_APPROACH;
const SPHINX: CardIndex = index::SPHINX_OF_JWAR_ISLE;

/// One cast with `before` in the graveyard; the Sphinx lies third from the
/// top. The game, the one cast, those before it and the Sphinx.
fn cast(before: usize) -> (Engine<RegistryLookup>, ObjectId, Vec<ObjectId>, ObjectId) {
    let mut hand = vec![APPROACH; before + 1];
    hand.extend([SPHINX, index::FOREST, index::FOREST]);
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let earlier = (0..before)
        .map(|_| kit::into_graveyard(&mut e, P0, APPROACH))
        .collect();
    let sphinx = kit::put_on_top(&mut e, P0, SPHINX);
    for _ in 0..2 {
        kit::put_on_top(&mut e, P0, index::FOREST);
    }
    let spell = in_hand(&e, P0, APPROACH).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, APPROACH);
    (e, spell, earlier, sphinx)
}

/// "Exile this spell and four cards named Sphinx's Approach from your
/// graveyard. If you do, search your library for a Sphinx creature card, put
/// it onto the battlefield": four of the five, after the two cards.
#[test]
fn the_fifth_calls_a_sphinx() {
    let (mut e, spell, earlier, sphinx) = cast(5);
    assert_eq!(kit::until_asked(&mut e), P0);
    assert_eq!(kit::cards_in_hand(&e, P0), 2, "the cards come first");
    e.apply(P0, PlayerAction::YesNo(true)).unwrap();
    let (_, options) = kit::card_choice(&mut e);
    assert_eq!(options.len(), 5);
    kit::choose(&mut e, &earlier[..4]);
    kit::resolve_with(&mut e, &[sphinx]);
    assert_eq!(kit::zone_of(&e, sphinx), Zone::Battlefield);
    for id in earlier[..4].iter().chain([&spell]) {
        assert_eq!(kit::zone_of(&e, *id), Zone::Exile);
    }
    assert_eq!(kit::zone_of(&e, earlier[4]), Zone::Graveyard);
}

/// A no costs nothing, and with three nobody is asked.
#[test]
fn without_the_price_it_is_two_cards() {
    for before in [4, 3] {
        let (mut e, spell, earlier, sphinx) = cast(before);
        if before == 4 {
            assert_eq!(kit::until_asked(&mut e), P0);
            e.apply(P0, PlayerAction::YesNo(false)).unwrap();
        }
        kit::settle(&mut e);
        assert_eq!(kit::cards_in_hand(&e, P0), 2);
        assert_eq!(kit::zone_of(&e, sphinx), Zone::Library);
        for id in earlier.iter().chain([&spell]) {
            assert_eq!(kit::zone_of(&e, *id), Zone::Graveyard);
        }
    }
}
