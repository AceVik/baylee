//! `dead_man_s_chest.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Exile cards equal to its power from the top of its owner's library": six
/// for a Craw Wurm, and none in a game below rules revision 10.
#[test]
fn a_wurm_is_worth_six_cards() {
    let chest = index::DEAD_MAN_S_CHEST;
    for (revision, exiled) in [(9, 0), (10, 6)] {
        let hand = [chest, index::MURDER];
        let mut e = lk::game_at(revision, SEED, &[], &[index::CRAW_WURM], &hand, &[]);
        let wurm = lk::obj(&e, P1, index::CRAW_WURM);
        lk::float(&mut e, P0, &[(ManaColor::Black, 5)]);
        lk::cast_at(&mut e, P0, chest, &[wurm], &[]);
        lk::cast_at(&mut e, P0, index::MURDER, &[wurm], &[]);
        let exile = e.state().zones.list(ZoneLocation::Exile(P1)).len();
        assert_eq!(exile, exiled, "revision {revision}");
    }
}
