//! Currency Converter — {1} — Artifact
//! A land becomes a Treasure, anything else a Rogue.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_card_testkit::card_tests::token_helpers::named;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("981298e6-ddee-49c0-9377-f47f019b4138")
}

/// "{2}, {T}: Draw a card, then discard a card.", "Whenever you discard a card,
/// you may exile that card from your graveyard." and "{T}: Put a card exiled
/// with this artifact into its owner's graveyard. If it's a land card, create a
/// Treasure token. If it's a nonland card, create a 2/2 black Rogue creature
/// token."
#[test]
fn a_discarded_card_is_changed_into_a_token() {
    for (spent, treasures, rogues) in [(index::SWAMP, 1, 0), (index::GRIZZLY_BEARS, 0, 1)] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[spent], &[]);
        let converter = kit::obj(&e, P0, card());
        let discarded = in_hand(&e, P0, spent).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
        activate(&mut e, P0, card(), 1);
        drive(&mut e, stack_is_empty, |_, pending| match pending {
            Pending::DiscardChoice { .. } | Pending::ChooseCards { .. } => {
                Some(PlayerAction::ChooseObjects {
                    objects: vec![discarded],
                })
            }
            Pending::YesNo { player, .. } => {
                assert_eq!(*player, P0);
                Some(PlayerAction::YesNo(true))
            }
            _ => None,
        });
        assert_eq!(kit::zone_of(&e, discarded), Zone::Exile);

        let state = e.dev_state_mut(P0).expect("the harness may set up");
        state.set_tapped(converter, false);
        e.refresh_offer();
        activate(&mut e, P0, card(), 2);
        drive(&mut e, stack_is_empty, |_, pending| match pending {
            Pending::ChooseCards { options, .. } => {
                assert_eq!(options.as_slice(), [discarded]);
                Some(PlayerAction::ChooseObjects {
                    objects: vec![discarded],
                })
            }
            _ => None,
        });
        assert_eq!(kit::zone_of(&e, discarded), Zone::Graveyard);
        assert_eq!(named(&e, "Treasure").len(), treasures);
        assert_eq!(named(&e, "Rogue").len(), rogues);
    }
}

/// With nothing exiled there is no card to be a land or not.
#[test]
fn an_empty_converter_makes_nothing() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    assert!(named(&e, "Treasure").is_empty() && named(&e, "Rogue").is_empty());
}
