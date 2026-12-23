//! Zimone's Hypothesis: a counter first, then the odd or the even go home.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ae27fa09-ab73-44b4-8e86-44d626ec221d")
}

/// The counter makes the Bears odd: with the odd go the Bears and the Giant,
/// with the even only the Wall, whose power is zero.
#[test]
fn the_counter_changes_which_go_home() {
    for (choice, gone) in [(0, [true, true, false]), (1, [false, false, true])] {
        let board = [
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
            index::WALL_OF_STONE,
        ];
        let mut e = kit::game_now(SEED, &board, &[], &[card()], &[]);
        let ids = board.map(|c| kit::obj(&e, P0, c));
        cast_with_floating(&mut e, P0, card());
        let (chooser, offered) = kit::card_choice(&mut e);
        assert_eq!((chooser, offered.len()), (P0, 3));
        kit::choose(&mut e, &[ids[0]]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        e.apply(P0, PlayerAction::ChooseMode(choice)).unwrap();
        kit::settle(&mut e);
        let home = ids.map(|id| kit::zone_of(&e, id) == Zone::Hand);
        assert_eq!(home, gone, "choice {choice}");
    }
}
