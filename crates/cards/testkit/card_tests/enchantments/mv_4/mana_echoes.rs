//! Mana Echoes: a Goblin is worth all your Goblins.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("369e90e5-a31b-49cc-b594-8a853f244be1")
}

/// The second Goblin counts itself and the first; a Giant only himself, and
/// their Goblin counts yours.
#[test]
fn a_creature_is_worth_its_kin() {
    let (raiders, brigade) = (index::MONS_S_GOBLIN_RAIDERS, index::GOBLIN_BALLOON_BRIGADE);
    for (seat, spell, mana) in [
        (P0, brigade, 2),
        (P0, index::HILL_GIANT, 1),
        (P1, brigade, 1),
    ] {
        let board = [card(), raiders, index::GRIZZLY_BEARS];
        let mut e = kit::game_now(SEED, &board, &[], &[spell], &[spell]);
        if seat == P1 {
            kit::next_main(&mut e, P1);
        }
        cast_with_floating(&mut e, seat, spell);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        let before = kit::pool_of(&e, P0, ManaColor::Colorless);
        kit::yes_no(&mut e, true);
        let got = kit::pool_of(&e, P0, ManaColor::Colorless) - before;
        assert_eq!(got, mana, "{spell:?} of {seat:?}");
    }
}
