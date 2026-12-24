//! `cards/sorceries/mv_5/single_combat.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

/// Player 0 casts Single Combat with two creatures against three, and each player
/// keeps one. Whether player 0's sacrifice waited for player 1's choice.
#[track_caller]
fn played(revision: u16) -> bool {
    let combat = index::SINGLE_COMBAT;
    let mut e = lk::game_at(
        revision,
        SEED,
        &[index::GRIZZLY_BEARS, index::GRIZZLY_BEARS, forest()],
        &[index::GRIZZLY_BEARS; 3],
        &[combat, index::ORNITHOPTER],
        &[index::ORNITHOPTER],
    );
    assert!(lk::castable(&e, lk::P0, index::ORNITHOPTER));
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, lk::P0, combat);
    let waits = lk::each_keeps(&mut e, [2, 3], 1);
    for seat in [lk::P0, lk::P1] {
        assert_eq!(all_on_battlefield(&e, seat, index::GRIZZLY_BEARS).len(), 1);
    }
    assert!(
        on_battlefield(&e, lk::P0, forest()).is_some(),
        "no creature"
    );
    assert!(!lk::castable(&e, lk::P0, index::ORNITHOPTER));
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!lk::castable(&e, lk::P1, index::ORNITHOPTER));
    waits
}

/// "Each player chooses a creature or planeswalker they control, then sacrifices
/// the rest. Players can't cast creature or planeswalker spells until the end of
/// your next turn."
#[test]
fn single_combat_leaves_one_creature_each_and_stops_creature_spells() {
    assert!(played(RULES_REVISION));
}

/// `COMPAT(rules_revision 7)`: below it player 0's rest was sacrificed before
/// player 1 was asked.
#[test]
fn below_revision_7_single_combat_did_not_wait() {
    for revision in [0, 6] {
        assert!(!played(revision));
    }
}
