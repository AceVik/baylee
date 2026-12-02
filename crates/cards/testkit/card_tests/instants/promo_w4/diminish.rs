//! `cards/instants/mv_1/diminish.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "3e554ab4-8179-4d3e-84ba-9a67b51cff7f"
fn diminish() -> CardIndex {
    card_index("3e554ab4-8179-4d3e-84ba-9a67b51cff7f")
}

/// Diminish (`{U}`): sets target creature's base power and toughness to 1/1
/// until end of turn without removing its abilities, reverting after cleanup.
#[test]
fn diminish_sets_base_pt_to_1_1_keeps_abilities_and_reverts() {
    let mut engine = lk::game(SEED, &[], &[index::SERRA_ANGEL], &[diminish()], &[]);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut engine, P0, diminish(), &[angel], &[]);

    assert_eq!(pt(&engine, angel), (1, 1));
    assert!(
        keywords(&engine, angel).contains(KeywordSet::FLYING),
        "Diminish does not remove abilities"
    );
    assert!(keywords(&engine, angel).contains(KeywordSet::VIGILANCE));

    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, angel), (4, 4));
}
