//! `cards/sorceries/mv_6/razia_s_purification.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

/// Player 0 casts Razia's Purification with five permanents against four, and each
/// player keeps three. Whether player 0's sacrifices waited for player 1's choice.
#[track_caller]
fn played(revision: u16) -> bool {
    let bears = index::GRIZZLY_BEARS;
    let mine = [forest(), forest(), forest(), bears, bears];
    let theirs = [island(), island(), bears, index::ORNITHOPTER];
    let card = index::RAZIA_S_PURIFICATION;
    let mut e = lk::game_at(revision, SEED, &mine, &theirs, &[card], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::White, 5)],
    );
    cast_with_floating(&mut e, lk::P0, card);
    let waits = lk::each_keeps(&mut e, [5, 4], 3);
    let left = |seat, cards: &[CardIndex]| -> usize {
        cards
            .iter()
            .map(|&card| all_on_battlefield(&e, seat, card).len())
            .sum()
    };
    assert_eq!(left(lk::P0, &[forest(), bears]), 3);
    assert_eq!(left(lk::P1, &[island(), bears, index::ORNITHOPTER]), 3);
    waits
}

/// "Each player chooses three permanents they control, then sacrifices the rest":
/// lands and creatures alike.
#[test]
fn razia_s_purification_leaves_three_permanents_each() {
    assert!(played(RULES_REVISION));
}

/// `COMPAT(rules_revision 7)`: below it player 0's rest was sacrificed before
/// player 1 was asked.
#[test]
fn below_revision_7_razia_s_purification_did_not_wait() {
    for revision in [0, 6] {
        assert!(!played(revision));
    }
}
