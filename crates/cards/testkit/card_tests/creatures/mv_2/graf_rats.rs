//! `cards/creatures/mv_2/graf_rats.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn with_the_scavengers_it_becomes_chittering_host_at_combat() {
    let mut e = kit::game_now(
        SEED,
        &[
            card_index("852edc00-9d98-427c-9869-7d0c8c121118"),
            index::MIDNIGHT_SCAVENGERS,
        ],
        &[],
        &[],
        &[],
    );
    kit::to_step(&mut e, P0, Step::DeclareAttackers);
    let board = e.state().zones.list(ZoneLocation::Battlefield).clone();
    assert_eq!(board.len(), 1, "one melded permanent");
    assert_eq!(pt(&e, board[0]), (5, 6));
    assert!(keywords(&e, board[0]).contains(KeywordSet::HASTE.union(KeywordSet::MENACE)));
}
