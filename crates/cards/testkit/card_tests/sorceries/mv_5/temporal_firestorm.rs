//! `cards/sorceries/mv_5/temporal_firestorm.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Kicked once, one creature phases out of the five damage; unkicked, none.
#[test]
fn each_kick_saves_one_permanent_from_the_damage() {
    for kicked in [true, false] {
        let spell = index::TEMPORAL_FIRESTORM;
        let mut e = kit::game_now(
            SEED,
            &[index::GRIZZLY_BEARS, index::HILL_GIANT],
            &[index::HILL_GIANT],
            &[spell],
            &[],
        );
        let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
        let giants = [P0, P1].map(|p| kit::obj(&e, p, index::HILL_GIANT));
        kit::float(&mut e, P0, &[(ManaColor::Red, 5), (ManaColor::White, 2)]);
        cast_with_floating(&mut e, P0, spell);
        let mut asked = 0;
        while matches!(e.pending(), Pending::YesNo { .. }) {
            kit::yes_no(&mut e, kicked && asked == 0);
            asked += 1;
        }
        assert!(asked >= 1);
        kit::resolve_with(&mut e, &[bears]);
        for giant in giants {
            assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
        }
        assert_eq!(
            kit::zone_of(&e, bears) == Zone::Graveyard,
            !kicked,
            "kicked: {kicked}"
        );
        assert_eq!(kit::pool_total(&e, P0), if kicked { 0 } else { 2 });
    }
}
