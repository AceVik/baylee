//! Sorin the Mirthless, played: a card for its price in blood, a Vampire, and thirteen.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fbffaf9f-40e7-4113-a037-533b733cebce")
}

#[test]
fn the_top_card_costs_its_mana_value_in_life() {
    for take in [true, false] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[gray_ogre()], &[]);
        let ogre = kit::put_on_top(&mut e, P0, gray_ogre());
        activate(&mut e, P0, card(), 0);
        let (chooser, offer) = kit::card_choice(&mut e);
        assert_eq!((chooser, offer), (P0, vec![ogre]));
        kit::choose(
            &mut e,
            if take {
                std::slice::from_ref(&ogre)
            } else {
                &[]
            },
        );
        kit::settle(&mut e);
        let (zone, left) = if take {
            (Zone::Hand, 17)
        } else {
            (Zone::Library, 20)
        };
        assert_eq!((kit::zone_of(&e, ogre), kit::life(&e, P0)), (zone, left));
    }
}

#[test]
fn he_makes_a_vampire() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    let made = tokens_of(&e, P0);
    assert_eq!(made.len(), 1);
    assert_eq!(pt(&e, made[0]), (2, 3));
    assert!(keywords(&e, made[0]).contains(
        baylee_cards_dsl::KeywordSet::FLYING.union(baylee_cards_dsl::KeywordSet::LIFELINK)
    ));
}

#[test]
fn the_last_ability_takes_and_gives_thirteen() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let sorin = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, sorin, baylee_cards_dsl::CounterKind::Loyalty, 7);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[P1]);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (33, 7));
}
