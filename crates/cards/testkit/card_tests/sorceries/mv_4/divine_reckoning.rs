//! `cards/sorceries/mv_4/divine_reckoning.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

/// Player 0 casts Divine Reckoning with three creatures against three, and each
/// player keeps one; then again out of the graveyard. Whether the destruction waited
/// for player 1's choice.
#[track_caller]
fn played(revision: u16) -> bool {
    let bears = index::GRIZZLY_BEARS;
    let myr = index::DARKSTEEL_MYR;
    let card = index::DIVINE_RECKONING;
    let theirs = [bears, bears, myr];
    let mut e = lk::game_at(revision, SEED, &[bears; 3], &theirs, &[card], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 4)]);
    cast_with_floating(&mut e, lk::P0, card);
    let waits = lk::each_keeps(&mut e, [3, 3], 1);
    assert_eq!(all_on_battlefield(&e, lk::P0, bears).len(), 1);
    assert_eq!(all_on_battlefield(&e, lk::P1, bears).len(), 1);
    assert!(on_battlefield(&e, lk::P1, myr).is_some(), "indestructible");

    let spent = in_graveyard(&e, lk::P0, card).expect("a sorcery that resolved");
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 7)]);
    e.apply(lk::P0, PlayerAction::CastSpell { card: spent })
        .expect("flashback is offered");
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let mode = choose_cast_kind(&e, CastModeKind::Flashback);
        e.apply(lk::P0, PlayerAction::ChooseMode(mode)).unwrap();
    }
    lk::each_keeps(&mut e, [1, 2], 1);
    assert_eq!(all_on_battlefield(&e, lk::P0, bears).len(), 1);
    assert!(in_graveyard(&e, lk::P0, card).is_none(), "exiled");
    waits
}

/// "Each player chooses a creature they control. Destroy the rest", and
/// "Flashback {5}{W}{W}".
#[test]
fn divine_reckoning_leaves_one_creature_each_and_flashes_back() {
    assert!(played(RULES_REVISION));
}

/// `COMPAT(rules_revision 7)`: below it player 0's rest was destroyed before
/// player 1 was asked.
#[test]
fn below_revision_7_divine_reckoning_did_not_wait() {
    for revision in [0, 6] {
        assert!(!played(revision));
    }
}
