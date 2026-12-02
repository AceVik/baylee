//! `cards/instants/mv_2/ovinize.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "98799336-a61e-4e35-ac30-51edb81301f6"
fn ovinize() -> CardIndex {
    card_index("98799336-a61e-4e35-ac30-51edb81301f6")
}

/// Ovinize (`{1}{U}`): target creature loses all abilities and becomes base
/// 0/1 until end of turn, restoring both abilities and P/T after cleanup.
#[test]
fn ovinize_strips_abilities_and_sets_base_pt_to_0_1_until_end_of_turn() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::SERRA_ANGEL],
        &[ovinize()],
        &[],
    );
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);
    assert!(keywords(&engine, angel).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, angel).contains(KeywordSet::VIGILANCE));
    assert_eq!(pt(&engine, angel), (4, 4));

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut engine, P0, ovinize(), &[angel], &[]);

    assert_eq!(pt(&engine, angel), (0, 1));
    assert!(!keywords(&engine, angel).contains(KeywordSet::FLYING));
    assert!(!keywords(&engine, angel).contains(KeywordSet::VIGILANCE));

    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, angel), (4, 4));
    assert!(keywords(&engine, angel).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, angel).contains(KeywordSet::VIGILANCE));
}
