//! `cards/creatures/artifacts/mv_3/cogwork_assembler.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::turn::Step;

/// Whether the copy of Ornithopter that Cogwork Assembler makes in player 1's
/// end step still has haste in player 0's main phase, at the rules of
/// `revision`. It is exiled at the end step after that.
fn haste_a_turn_later(revision: u16) -> bool {
    let board = [index::COGWORK_ASSEMBLER, index::ORNITHOPTER];
    let mut e = lk::game_at(revision, SEED, &board, &[], &[], &[]);
    let card = lk::obj(&e, lk::P0, index::ORNITHOPTER);
    lk::to_step(&mut e, lk::P1, Step::Upkeep);
    lk::to_step(&mut e, lk::P0, Step::End);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 7)]);
    lk::use_ability(&mut e, lk::P0, index::COGWORK_ASSEMBLER, 0, &[card], &[]);
    let token = tokens_of(&e, lk::P0)[0];
    assert!(keywords(&e, token).contains(KeywordSet::HASTE));

    lk::next_main(&mut e, lk::P0);
    let haste = keywords(&e, token).contains(KeywordSet::HASTE);
    lk::to_step(&mut e, lk::P1, Step::Upkeep);
    assert_eq!(tokens_of(&e, lk::P0), []);
    haste
}

/// "That token gains haste. Exile it at the beginning of the next end step."
/// Nothing ends the haste, so a token made in an end step has it for its
/// whole turn.
#[test]
fn cogwork_assembler_token_keeps_its_haste_into_the_next_turn() {
    assert!(haste_a_turn_later(RULES_REVISION));
    assert!(!haste_a_turn_later(5), "it ended with the turn");
}
