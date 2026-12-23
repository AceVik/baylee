//! Runo Stromkirk, played: a mighty creature on top turns them over, and Krothuss copies attackers.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("70d7d1a7-9d39-44ec-a4ea-a70ffa453d23")
}

#[test]
fn entering_it_puts_a_dead_creature_on_top() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), gray_ogre(), lightning_bolt()],
        &[],
    );
    let ogre = kit::into_graveyard(&mut e, P0, gray_ogre());
    kit::into_graveyard(&mut e, P0, lightning_bolt());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, card());
    assert_eq!(
        pass_until_targets(&mut e, P0),
        vec![ogre],
        "only the creature card"
    );
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::top_of(&e, P0, 1), vec![ogre]);
}

/// A creature card with mana value 6 turns Runo over; Krothuss then makes two copies of a Kraken
/// or one of anything else.
fn swing_with_krothuss(other: CardIndex) -> usize {
    let mut e = kit::game_now(
        SEED,
        &[card(), other],
        &[],
        &[index::COLOSSAL_DREADMAW],
        &[],
    );
    let runo = kit::obj(&e, P0, card());
    let other = kit::obj(&e, P0, other);
    let top = hand_to_library_top(&mut e, P0, index::COLOSSAL_DREADMAW);
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!((player, offered), (P0, vec![top]));
    kit::choose(&mut e, &[top]);
    kit::settle(&mut e);
    assert_eq!(e.state().object(runo).unwrap().face_index, 1, "Krothuss");
    assert_eq!(pt(&e, runo), (3, 5));
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(runo, Defender::Player(P1)), (other, Defender::Player(P1))],
        },
    )
    .unwrap();
    assert_eq!(
        pass_until_targets(&mut e, P0),
        vec![other],
        "another attacking creature"
    );
    kit::aim(&mut e, &[other], &[]);
    kit::settle(&mut e);
    let copies = tokens_of(&e, P0);
    assert!(copies.iter().all(|&t| kit::tapped(&e, t)));
    copies.len()
}

#[test]
fn krothuss_makes_one_copy_or_two_of_a_kraken() {
    assert_eq!(swing_with_krothuss(gray_ogre()), 1);
    assert_eq!(swing_with_krothuss(index::KRAKEN_HATCHLING), 2);
}

/// Revealing a small creature, or revealing nothing, leaves Runo as they are.
#[test]
fn a_small_creature_or_no_reveal_changes_nothing() {
    for (top, reveal) in [(gray_ogre(), true), (index::COLOSSAL_DREADMAW, false)] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[top], &[]);
        let runo = kit::obj(&e, P0, card());
        let top = hand_to_library_top(&mut e, P0, top);
        kit::card_choice(&mut e);
        kit::choose(
            &mut e,
            if reveal {
                std::slice::from_ref(&top)
            } else {
                &[]
            },
        );
        kit::settle(&mut e);
        assert_eq!(e.state().object(runo).unwrap().face_index, 0);
        assert_eq!(kit::top_of(&e, P0, 1), vec![top], "the card stays on top");
    }
}
