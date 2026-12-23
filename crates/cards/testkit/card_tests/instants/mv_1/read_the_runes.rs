//! Read the Runes — {X}{U} — Instant
//! Every card read is paid for, in cards or in permanents.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("74316be1-041f-4a2e-a296-0b496f90ca25")
}

/// "Draw X cards. For each card drawn this way, discard a card unless you
/// sacrifice a permanent." Two cards: the first is paid for with the Ring, the
/// second with a card.
#[test]
fn two_cards_are_paid_for_one_by_one() {
    let (ring, bolt) = (index::SOL_RING, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[ring], &[], &[card(), bolt], &[]);
    let (stone, spare) = (kit::obj(&e, P0, ring), in_hand(&e, P0, bolt).unwrap());
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    kit::announce(&mut e, P0, card(), 0, 2, &[], &[]);
    let mut offers = 0;
    drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::YesNo { player, .. } => {
            assert_eq!(*player, P0);
            offers += 1;
            Some(PlayerAction::YesNo(offers == 1))
        }
        Pending::DiscardChoice { count, .. } => {
            assert_eq!(*count, 1);
            Some(PlayerAction::ChooseObjects {
                objects: vec![spare],
            })
        }
        Pending::ChooseCards { options, .. } => {
            let pick = if options.contains(&stone) {
                stone
            } else {
                spare
            };
            Some(PlayerAction::ChooseObjects {
                objects: vec![pick],
            })
        }
        _ => None,
    });
    assert_eq!(kit::zone_of(&e, stone), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, spare), Zone::Graveyard);
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        2,
        "the two cards that were drawn"
    );
}
