//! Karumonix, the Rat King: toxic for itself and the other Rats of its
//! controller, and any number of Rats among the top five cards.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c017f54c-e4c0-411e-b8c1-eb20b1b86c56")
}

#[test]
fn every_rat_of_yours_poisons() {
    let own = [card(), index::TYPHOID_RATS, index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &own, &[], &[], &[]);
    let attackers = own.map(|card| kit::obj(&e, P0, card));
    kit::attack(&mut e, &attackers);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 14);
    assert_eq!(
        e.state().players[1].poison,
        2,
        "one for each Rat, none for the Bears"
    );
}

/// A Rat of an opponent is none "you control".
#[test]
fn an_opponents_rat_gains_nothing() {
    let mut e = kit::game_now(SEED, &[card()], &[index::TYPHOID_RATS], &[], &[]);
    let rats = kit::obj(&e, P1, index::TYPHOID_RATS);
    kit::next_main(&mut e, P1);
    let able = kit::attackers_offered(&mut e);
    assert!(able.contains(&rats));
    let attackers = vec![(rats, Defender::Player(P0))];
    e.apply(P1, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P0), 19);
    assert_eq!(e.state().players[0].poison, 0);
}

#[test]
fn it_finds_any_number_of_rats_among_five_cards() {
    let hand = [
        card(),
        index::TYPHOID_RATS,
        index::RELENTLESS_RATS,
        index::GRIZZLY_BEARS,
    ];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let typhoid = kit::put_on_top(&mut e, P0, index::TYPHOID_RATS);
    let bears = kit::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
    let relentless = kit::put_on_top(&mut e, P0, index::RELENTLESS_RATS);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, card());
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert!(!offered.contains(&bears), "no Rat");
    kit::choose(&mut e, &[typhoid, relentless]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, typhoid), Zone::Hand);
    assert_eq!(kit::zone_of(&e, relentless), Zone::Hand);
    assert_eq!(kit::zone_of(&e, bears), Zone::Library);
    assert!(
        !kit::top_of(&e, P0, 3).contains(&bears),
        "the rest is at the bottom"
    );
}
