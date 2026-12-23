//! Knollspine Dragon, played: all the damage one opponent was dealt this turn, by anybody.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::{P2, answer, hands, table};
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9d834f1b-a4b5-4676-bb6d-2ffc6b3bccd2")
}

/// Player 1 took three from a Bolt and three from a Helix, player 2 three from a Bolt;
/// the Dragon's trigger aims at player 1 and its question is open.
fn board() -> Engine<RegistryLookup> {
    let mut e = table(
        SEED,
        &[
            (
                &[],
                &[
                    card(),
                    index::LIGHTNING_BOLT,
                    index::LIGHTNING_BOLT,
                    index::LIGHTNING_HELIX,
                    index::DIVINATION,
                    index::MURDER,
                ],
            ),
            (&[], &[]),
            (&[], &[]),
        ],
    );
    kit::float(&mut e, P0, &[(ManaColor::Red, 4), (ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[], &[P1]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[], &[P2]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_HELIX, &[], &[P1]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 7)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[], &[P1]);
    kit::until_asked(&mut e);
    e
}

#[test]
fn the_hand_becomes_as_many_cards_as_that_opponent_took_damage() {
    let mut e = board();
    let divination = in_hand(&e, P0, index::DIVINATION).unwrap();
    answer(&mut e, P0, true);
    kit::settle(&mut e);
    assert_eq!(
        kit::zone_of(&e, divination),
        Zone::Graveyard,
        "the whole hand"
    );
    assert_eq!(hands(&e)[0], 6, "three and three, not player 2's");
}

#[test]
fn it_may_be_declined_and_then_neither_half_happens() {
    let mut e = board();
    let before = hands(&e)[0];
    answer(&mut e, P0, false);
    kit::settle(&mut e);
    assert_eq!(hands(&e)[0], before);
    assert!(in_hand(&e, P0, index::DIVINATION).is_some());
}

#[test]
fn damage_of_an_earlier_turn_does_not_count() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), index::LIGHTNING_BOLT], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[], &[P1]);
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 7)]);
    cast_with_floating(&mut e, P0, card());
    kit::until_asked(&mut e);
    answer(&mut e, P0, true);
    kit::settle(&mut e);
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        0,
        "the hand is gone for nothing"
    );
}
