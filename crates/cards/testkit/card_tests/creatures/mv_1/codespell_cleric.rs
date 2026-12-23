//! Codespell Cleric: a counter when it was the second spell of the turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4388af80-118f-4bf4-8fd7-e68c58398ee8")
}

/// Not the first spell and not the third, though that is one after a second.
#[test]
fn only_as_the_second_spell() {
    for (before, counters) in [(0, 0), (1, 1), (2, 0)] {
        let mut hand = vec![index::LLANOWAR_ELVES; before];
        hand.push(card());
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[bears], &[], &hand, &[]);
        for _ in 0..before {
            kit::cast_at(&mut e, P0, index::LLANOWAR_ELVES, &[], &[]);
        }
        let target = kit::obj(&e, P0, bears);
        cast_with_floating(&mut e, P0, card());
        kit::resolve_with(&mut e, &[target]);
        assert_eq!(
            counters_on(&e, target, CounterKind::P1P1),
            counters,
            "{before} before it"
        );
    }
}
