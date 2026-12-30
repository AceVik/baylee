//! `cards/sorceries/mv_6/mindculling.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "955a7f4d-7100-4d8b-818c-be8651d0ebe6"
fn mindculling() -> CardIndex {
    card_index("955a7f4d-7100-4d8b-818c-be8651d0ebe6")
}

#[test]
fn caster_draws_before_the_discard_choice() {
    use legends_kit::{self as lk, P0, P1};
    for revision in [8, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[mindculling()],
            &[island(), forest(), plains()],
        );
        lk::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
        cast_with_floating(&mut e, P0, mindculling());
        match e.pending() {
            Pending::ChoosePlayer { .. } => lk::aim_player(&mut e, P1),
            Pending::ChooseTargets { .. } => lk::aim(&mut e, &[], &[P1]),
            _ => {}
        }
        let (who, options) = lk::card_choice(&mut e);
        assert_eq!(who, P1);
        assert_eq!(lk::cards_in_hand(&e, P0), if revision < 9 { 0 } else { 2 });
        lk::choose(&mut e, &options[..2]);
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, P1), 1);
    }
}

/// Mindculling: "You draw two cards and target opponent discards two cards."
///
/// Only an opponent is on the menu; they discard two of three, the caster
/// draws two.
#[test]
fn mindculling_draws_two_and_makes_the_opponent_discard_two() {
    let mut engine = table_with_their_hand(
        967,
        &[mindculling()],
        &[island(); 6],
        &[],
        &[],
        &[forest(), plains(), island()],
    );
    let (hand_before, library_before) = (hand_len(&engine, me()), library_len(&engine, me()));
    let (_, players, asked) = cast_at_player_asked(&mut engine, mindculling(), them());
    assert!(players.contains(&them()), "the opponent: {players:?}");
    assert!(!players.contains(&me()), "not the caster: {players:?}");
    assert_eq!(hand_len(&engine, me()), hand_before - 1 + 2);
    assert_eq!(library_len(&engine, me()), library_before - 2);
    assert_eq!(hand_len(&engine, them()), 1, "three less two");
    assert_eq!(graveyard_len(&engine, them()), 2);
    for question in &asked {
        let Pending::ChooseCards { player, .. } = question else {
            panic!("only discards are asked: {question:?}")
        };
        assert_eq!(*player, them());
    }
}
