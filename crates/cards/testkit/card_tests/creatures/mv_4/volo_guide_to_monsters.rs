//! Volo, Guide to Monsters: the first of a kind comes twice.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f105960e-6609-4192-afc0-e243013b7cc1")
}

/// "A creature spell that doesn't share a creature type with a creature you
/// control or a creature card in your graveyard": the first Goblin is copied,
/// the next is not, and an Elf with another in the graveyard is not.
#[test]
fn the_first_goblin_comes_twice() {
    let (raiders, brigade) = (index::MONS_S_GOBLIN_RAIDERS, index::GOBLIN_BALLOON_BRIGADE);
    let hand = [raiders, brigade, index::LLANOWAR_ELVES];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    kit::into_graveyard(&mut e, P0, index::ELVISH_ARCHERS);
    for (spell, tokens) in [(raiders, 1), (brigade, 1), (index::LLANOWAR_ELVES, 1)] {
        kit::cast_at(&mut e, P0, spell, &[], &[]);
        assert_eq!(tokens_of(&e, P0).len(), tokens, "{spell:?}");
    }
}
