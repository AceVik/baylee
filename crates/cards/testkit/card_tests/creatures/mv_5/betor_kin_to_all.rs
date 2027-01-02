//! `betor_kin_to_all.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// A card at ten, an untapped creature at twenty, half a life at forty.
#[test]
fn three_steps_of_toughness() {
    let betor = card_index("826a0db6-195a-4697-9bd6-f544b279e3cf");
    let (wall, wurm) = (index::WALL_OF_STONE, index::CRAW_WURM);
    for (walls, cards, tapped, life) in [(0, 1, true, 20), (2, 1, false, 20), (4, 1, false, 10)] {
        let mut board = vec![betor, wurm];
        board.extend(vec![wall; walls]);
        let mut e = lk::game_now(SEED, &board, &[wall], &[index::TWIDDLE], &[]);
        let id = lk::obj(&e, P0, wurm);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut e, P0, index::TWIDDLE);
        lk::aim(&mut e, &[id], &[]);
        lk::resolve_with(&mut e, &[]);
        assert!(lk::tapped(&e, id));
        lk::to_step(&mut e, P0, Step::End);
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, P0), cards);
        assert_eq!((lk::tapped(&e, id), lk::life(&e, P1)), (tapped, life));
    }
}
