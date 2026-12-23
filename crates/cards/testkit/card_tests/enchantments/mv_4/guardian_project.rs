//! Guardian Project: a card for every new name.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4f9e07ae-6341-4b46-9f77-f17ab659d266")
}

/// The first Bears are new, the second are not, and a Giant with another in
/// the graveyard is not either.
#[test]
fn only_a_new_name_draws() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let hand = [bears, bears, giant, index::LLANOWAR_ELVES];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    kit::into_graveyard(&mut e, P0, giant);
    for (creature, drawn) in [
        (bears, 1),
        (bears, 0),
        (giant, 0),
        (index::LLANOWAR_ELVES, 1),
    ] {
        let before = kit::cards_in_hand(&e, P0);
        kit::cast_at(&mut e, P0, creature, &[], &[]);
        assert_eq!(
            kit::cards_in_hand(&e, P0),
            before - 1 + drawn,
            "{creature:?}"
        );
    }
}
