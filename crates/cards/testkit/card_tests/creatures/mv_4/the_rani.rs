//! `the_rani.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The Mark makes another creature 2/2 bigger and goads it. A goaded creature
/// that hurts an opponent is a clue, one that hurts The Rani's player is not.
#[test]
fn a_marked_creature_must_attack_and_leaves_a_clue() {
    let rani = card_index("ac9b0bdf-caf8-4dba-a900-e59de35e77d7");
    for own in [true, false] {
        let board = [index::GRIZZLY_BEARS];
        let (mine, theirs): (&[CardIndex], &[CardIndex]) =
            if own { (&board, &[]) } else { (&[], &board) };
        let mut e = lk::game_now(SEED, mine, theirs, &[rani], &[]);
        let bears = lk::obj(&e, if own { P0 } else { P1 }, index::GRIZZLY_BEARS);
        lk::float(
            &mut e,
            P0,
            &[
                (ManaColor::Blue, 2),
                (ManaColor::Black, 1),
                (ManaColor::Red, 1),
            ],
        );
        cast_with_floating(&mut e, P0, rani);
        lk::go_on(&mut e);
        lk::aim(&mut e, &[bears], &[]);
        lk::settle(&mut e);
        assert_eq!(pt(&e, bears), (4, 4));
        assert_eq!(lk::token_names(&e, P0), ["Mark of the Rani"]);
        if !own {
            pass_until(&mut e, |e| e.state().turn.active == P1);
        }
        assert_eq!(lk::attackers_offered(&mut e), [bears]);
        lk::declare(&mut e, &[bears]);
        lk::block(&mut e, &[]);
        lk::through_combat(&mut e);
        let clues = lk::token_names(&e, P0)
            .iter()
            .filter(|n| *n == "Clue")
            .count();
        assert_eq!(clues, usize::from(own));
    }
}
