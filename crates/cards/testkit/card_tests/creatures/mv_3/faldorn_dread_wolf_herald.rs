//! Faldorn, Dread Wolf Herald — {1}{R}{G} — Legendary Creature — Human Druid (3/3)
//! What comes out of exile brings a Wolf.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::token_helpers::named;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d8e6294d-51cc-44ff-8bc6-b0a168e4f423")
}

/// "{1}, {T}, Discard a card: Exile the top card of your library. You may play
/// it this turn." and "Whenever you cast a spell from exile or a land you
/// control enters from exile, create a 2/2 green Wolf creature token."
#[test]
fn a_spell_and_a_land_played_from_exile_are_a_wolf_each() {
    let (memnite, forest) = (index::MEMNITE, index::FOREST);
    for exiled in [memnite, forest] {
        let hand = [exiled, index::SWAMP];
        let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
        let top = kit::put_on_top(&mut e, P0, exiled);
        let fodder = in_hand(&e, P0, index::SWAMP).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
        activate(&mut e, P0, card(), 2);
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            kit::choose(&mut e, &[fodder]);
        }
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, fodder), Zone::Graveyard);
        assert_eq!(kit::zone_of(&e, top), Zone::Exile);
        assert!(named(&e, "Wolf").is_empty());
        let play = if exiled == forest {
            PlayerAction::PlayLand { card: top }
        } else {
            PlayerAction::CastSpell { card: top }
        };
        e.apply(P0, play).unwrap();
        kit::settle(&mut e);
        assert_eq!(on_battlefield(&e, P0, exiled), Some(top));
        let wolves = named(&e, "Wolf");
        assert_eq!(wolves.len(), 1);
        assert_eq!(pt(&e, wolves[0]), (2, 2));
    }
}

/// A spell and a land out of the hand bring nothing.
#[test]
fn the_hand_brings_no_wolf() {
    let (memnite, forest) = (index::MEMNITE, index::FOREST);
    let mut e = kit::game_now(SEED, &[card()], &[], &[memnite, forest], &[]);
    kit::cast_at(&mut e, P0, memnite, &[], &[]);
    let land = in_hand(&e, P0, forest).unwrap();
    e.apply(P0, PlayerAction::PlayLand { card: land }).unwrap();
    kit::settle(&mut e);
    assert!(named(&e, "Wolf").is_empty());
}
