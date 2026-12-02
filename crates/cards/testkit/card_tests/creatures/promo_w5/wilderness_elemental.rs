//! `csp/wilderness_elemental.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn wilderness_elemental() -> CardIndex {
    card_index("478d1acf-93fa-4695-83be-693b839ebf80")
}

/// Trample */3 whose power equals the number of nonbasic lands your opponents
/// control (ignoring your nonbasics and opponents' basics).
#[test]
fn wilderness_elemental_counts_only_opponents_nonbasic_lands() {
    let mut e = lk::game(
        SEED,
        &[wilderness_elemental(), badlands()],
        &[forest(), badlands(), index::COMMAND_TOWER],
        &[],
        &[index::DARKSTEEL_CITADEL],
    );
    let elem = lk::obj(&e, lk::P0, wilderness_elemental());
    assert!(keywords(&e, elem).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, elem), (2, 3));

    reach_their_main_phase(&mut e, lk::P1);
    play_land(&mut e, lk::P1, index::DARKSTEEL_CITADEL);
    assert_eq!(pt(&e, elem), (3, 3));
}
