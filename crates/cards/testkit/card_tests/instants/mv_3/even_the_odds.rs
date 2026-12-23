//! Even the Odds: three Soldiers, for the player who is behind.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("6cd3605c-7885-4d32-8585-3b0b0f733702")
}

/// "Cast this spell only if you control fewer creatures than each opponent."
#[test]
fn it_is_castable_only_from_behind_and_makes_three_soldiers() {
    let bears = index::GRIZZLY_BEARS;
    for (theirs, behind) in [(&[bears, bears][..], true), (&[bears][..], false)] {
        let mut e = kit::game_now(SEED, &[bears], theirs, &[card()], &[]);
        kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
        assert_eq!(kit::castable(&e, P0, card()), behind);
        if behind {
            kit::cast_at(&mut e, P0, card(), &[], &[]);
            let soldiers = tokens_of(&e, P0);
            assert_eq!(soldiers.len(), 3);
            assert!(soldiers.iter().all(|s| pt(&e, *s) == (1, 1)));
        }
    }
}
