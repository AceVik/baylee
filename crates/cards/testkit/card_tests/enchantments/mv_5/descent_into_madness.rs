//! Descent into Madness, played over two upkeeps: permanents and cards from the hand,
//! chosen one player after the other and exiled together.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::hands;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("88d42e0e-3921-4873-a53b-146220341f76")
}

fn exiled(e: &Engine<RegistryLookup>) -> usize {
    [P0, P1]
        .into_iter()
        .map(|p| e.state().zones.list(ZoneLocation::Exile(p)).len())
        .sum()
}

#[test]
fn each_player_chooses_among_board_and_hand_and_all_of_it_goes_at_once() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre()],
        &[serra_angel()],
        &[],
        &[index::DIVINATION, index::MURDER],
    );
    let descent = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P0, gray_ogre());
    let angel = kit::obj(&e, P1, serra_angel());
    // Player 1's turn first, then the upkeep of player 0.
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P0, "whose upkeep it is chooses first");
    assert_eq!(
        counters_on(&e, descent, baylee_cards_dsl::counters::DESPAIR),
        1
    );
    assert!(options.contains(&ogre) && options.contains(&descent));
    assert!(!options.contains(&angel));
    kit::choose(&mut e, &[ogre]);
    assert_eq!(
        kit::zone_of(&e, ogre),
        Zone::Battlefield,
        "not before everybody chose"
    );
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P1);
    let murder = in_hand(&e, P1, index::MURDER).unwrap();
    assert!(options.contains(&murder) && options.contains(&angel));
    assert!(!options.contains(&ogre));
    let before = hands(&e)[1];
    kit::choose(&mut e, &[murder]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
    assert_eq!(kit::zone_of(&e, murder), Zone::Exile);
    assert_eq!(kit::zone_of(&e, angel), Zone::Battlefield, "one each");
    assert_eq!(hands(&e)[1], before - 1);
    assert_eq!(exiled(&e), 2);
}

#[test]
fn a_card_chosen_in_a_hand_stays_hidden_from_the_players_after() {
    let mut e = kit::game_now(SEED, &[card()], &[serra_angel()], &[index::DIVINATION], &[]);
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    let divination = in_hand(&e, P0, index::DIVINATION).unwrap();
    assert!(options.contains(&divination));
    kit::choose(&mut e, &[divination]);
    let held = e.held_choices();
    assert_eq!(held.len(), 1, "they know that a card was chosen: {held:?}");
    assert_eq!(held[0].player, P0);
    assert_eq!(held[0].object, None, "and not which");
}

#[test]
fn the_number_grows_with_each_upkeep() {
    let mut e = kit::game_now(SEED, &[card()], &[serra_angel(), gray_ogre()], &[], &[]);
    let descent = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, descent, baylee_cards_dsl::counters::DESPAIR, 1);
    kit::card_choice(&mut e);
    let Pending::ChooseCards {
        player, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (P0, 2, 2));
}

/// As many as it had when it left: without the counter this ability would have put.
#[test]
fn if_it_has_left_its_last_counters_are_counted() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[serra_angel(), gray_ogre()],
        &[index::DISENCHANT],
        &[],
    );
    let descent = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, descent, baylee_cards_dsl::counters::DESPAIR, 2);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0
            && !stack_is_empty(e)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, index::DISENCHANT);
    kit::aim(&mut e, &[descent], &[]);
    kit::card_choice(&mut e);
    let Pending::ChooseCards { player, min, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!((player, min), (P0, 2));
}
