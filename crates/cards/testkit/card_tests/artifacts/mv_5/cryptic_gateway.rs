//! Cryptic Gateway: two Goblins let a Goblin in, a Goblin and a Giant nobody.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("abdc1c92-1434-47d3-abaa-debe047903b9")
}

/// "A creature card from your hand that shares a creature type with each
/// creature tapped this way": with each of them, not with one.
#[test]
fn two_goblins_let_a_goblin_in() {
    let (raiders, brigade) = (index::MONS_S_GOBLIN_RAIDERS, index::GOBLIN_BALLOON_BRIGADE);
    for (other, enters) in [(brigade, true), (index::HILL_GIANT, false)] {
        let hand = [index::GOBLIN_KING, index::LLANOWAR_ELVES];
        let mut e = kit::game_now(SEED, &[card(), raiders, other], &[], &hand, &[]);
        let tapped = [kit::obj(&e, P0, raiders), kit::obj(&e, P0, other)];
        let king = in_hand(&e, P0, index::GOBLIN_KING).expect("in hand");
        let elves = in_hand(&e, P0, index::LLANOWAR_ELVES).expect("in hand");
        activate(&mut e, P0, card(), 0);
        kit::resolve_with(&mut e, &[tapped[0], tapped[1], elves, king]);
        assert!(tapped.iter().all(|&id| kit::tapped(&e, id)));
        assert_eq!(
            kit::zone_of(&e, king) == Zone::Battlefield,
            enters,
            "{other:?}"
        );
        assert_eq!(kit::zone_of(&e, elves), Zone::Hand, "never an Elf");
    }
}
