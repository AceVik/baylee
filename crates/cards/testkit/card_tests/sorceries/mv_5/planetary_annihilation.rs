//! `cards/sorceries/mv_5/planetary_annihilation.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

/// Player 0 casts Planetary Annihilation with eight lands against seven, and each
/// player keeps six. Whether player 0's sacrifices waited for player 1's choice.
#[track_caller]
fn played(revision: u16) -> bool {
    let mut mine = vec![forest(); 8];
    mine.push(index::GRIZZLY_BEARS);
    let mut theirs = vec![island(); 7];
    theirs.extend([index::FORTRESS_CRAB, index::DARKSTEEL_COLOSSUS]);
    let card = index::PLANETARY_ANNIHILATION;
    let mut e = lk::game_at(revision, SEED, &mine, &theirs, &[card], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(&mut e, lk::P0, card);
    let waits = lk::each_keeps(&mut e, [8, 7], 6);
    assert_eq!(all_on_battlefield(&e, lk::P0, forest()).len(), 6);
    assert_eq!(all_on_battlefield(&e, lk::P1, island()).len(), 6);
    assert!(on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS).is_none());
    assert!(on_battlefield(&e, lk::P1, index::FORTRESS_CRAB).is_none());
    assert!(on_battlefield(&e, lk::P1, index::DARKSTEEL_COLOSSUS).is_some());
    waits
}

/// "Each player chooses six lands they control, then sacrifices the rest. Planetary
/// Annihilation deals 6 damage to each creature": a creature of toughness 6 dies,
/// one of toughness 11 does not.
#[test]
fn planetary_annihilation_leaves_six_lands_each_and_burns_every_creature() {
    assert!(played(RULES_REVISION));
}

/// `COMPAT(rules_revision 7)`: below it player 0's rest was sacrificed before
/// player 1 was asked.
#[test]
fn below_revision_7_planetary_annihilation_did_not_wait() {
    for revision in [0, 6] {
        assert!(!played(revision));
    }
}
