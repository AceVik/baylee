//! Sinister Waltz — {3}{B}{R} — Sorcery
//! Three are asked to dance, two get up, and one sinks to the bottom.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("36a7d1a6-4eb8-4ddc-942c-00fd2acbf2ee")
}

/// "Choose three target creature cards in your graveyard. Return two of them at
/// random to the battlefield and put the other on the bottom of your library."
#[test]
fn two_return_and_the_third_goes_to_the_bottom() {
    let cards = [index::GRIZZLY_BEARS, index::HILL_GIANT, index::CRAW_WURM];
    let mut hand = vec![card()];
    hand.extend_from_slice(&cards);
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let dead = cards.map(|c| kit::into_graveyard(&mut e, P0, c));
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Black, 1),
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 3),
        ],
    );
    kit::cast_at(&mut e, P0, card(), &dead, &[]);
    let (up, down): (Vec<_>, Vec<_>) = dead
        .into_iter()
        .partition(|id| kit::zone_of(&e, *id) == Zone::Battlefield);
    assert_eq!((up.len(), down.len()), (2, 1));
    let library = e.state().zones.list(ZoneLocation::Library(P0));
    assert_eq!(library.first(), Some(&down[0]), "the bottom card");
}

/// Two creature cards are not enough to choose from.
#[test]
fn it_needs_all_three() {
    let cards = [index::GRIZZLY_BEARS, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &[], &[], &[card(), cards[0], cards[1]], &[]);
    for c in cards {
        kit::into_graveyard(&mut e, P0, c);
    }
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Black, 1),
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 3),
        ],
    );
    assert!(!kit::castable(&e, P0, card()));
}
