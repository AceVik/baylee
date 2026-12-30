//! A borrowed permanent goes back to its owner.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::{generated::index, preset::RULES_REVISION};

#[test]
fn felidar_guardian_returns_the_permanent_to_its_owner() {
    let guardian = card_index("33869ba6-13e5-4e48-8963-92f7965648fb");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[index::GRIZZLY_BEARS],
            &[guardian],
            &[],
        );
        let bear = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
        baylee_engine::resolve::gain_control(&mut e.state, &[(bear, lk::P0)]);
        e.state.invalidate_projections();
        e.sync_static_effects_for_tests();
        e.refresh_offer();
        let was = e.state.object(bear).unwrap().version;
        lk::float(&mut e, lk::P0, &[(ManaColor::White, 4)]);
        cast_with_floating(&mut e, lk::P0, guardian);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        lk::aim(&mut e, &[bear], &[]);
        lk::go_on(&mut e);
        lk::may(&mut e, lk::P0, true);
        let back = e.state.object(bear).unwrap();
        assert_ne!(back.version, was);
        assert_eq!(back.zone, Zone::Battlefield);
        assert_eq!(back.controller, if revision == 8 { lk::P0 } else { lk::P1 });
    }
}
