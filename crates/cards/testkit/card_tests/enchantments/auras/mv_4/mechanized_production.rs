//! Mechanized Production: the eighth of a name wins.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::turn::Step;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("39d8406a-90c3-460c-b4e8-0f590573db51")
}

/// Six Sol Rings and their copy are seven, seven and their copy are eight; the
/// other artifact does not help.
#[test]
fn eight_of_a_name_win() {
    let ring = index::SOL_RING;
    for (rings, wins) in [(6, false), (7, true)] {
        let mut board = vec![ring; rings];
        board.push(index::ROD_OF_RUIN);
        let mut e = kit::game_now(SEED, &board, &[], &[card()], &[]);
        let host = kit::obj(&e, P0, index::ROD_OF_RUIN);
        let first = on_battlefield(&e, P0, ring).expect("a Sol Ring");
        assert_ne!(host, first);
        kit::cast_at(&mut e, P0, card(), &[first], &[]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::GameOver(_))
                || (e.state().turn.active == P0 && e.state().turn.step == Step::Draw)
        });
        assert_eq!(matches!(e.pending(), Pending::GameOver(_)), wins);
        assert_eq!(tokens_of(&e, P0).len(), 1);
    }
}
