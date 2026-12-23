//! Magus of the Scroll: a random card with the chosen name deals two damage.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("992df446-75a1-4174-9fde-9a912d332172")
}

/// "{3}, {T}: Choose a card name, then reveal a card at random from your hand.
/// If that card has the chosen name, this creature deals 2 damage to any
/// target."
#[test]
fn the_right_name_deals_two_damage() {
    for (named, life) in [(index::GRIZZLY_BEARS, 18), (index::HILL_GIANT, 20)] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[index::GRIZZLY_BEARS], &[]);
        kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
        activate(&mut e, P0, card(), 0);
        kit::aim(&mut e, &[], &[P1]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCardName { .. })
        });
        e.apply(
            P0,
            PlayerAction::ChooseCardName {
                card: named,
                face: 0,
            },
        )
        .unwrap();
        kit::settle(&mut e);
        assert_eq!(kit::life(&e, P1), life, "{named:?}");
        assert!(
            in_hand(&e, P0, index::GRIZZLY_BEARS).is_some(),
            "only revealed"
        );
    }
}
