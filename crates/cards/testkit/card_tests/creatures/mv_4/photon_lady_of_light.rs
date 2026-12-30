//! The attack trigger returns a borrowed creature to its owner.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::{generated::index, preset::RULES_REVISION};

#[test]
fn photon_lady_of_light_returns_the_creature_to_its_owner() {
    let photon = card_index("2d0aa801-1227-4226-8c27-3bdd441857aa");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[photon], &[index::GRIZZLY_BEARS], &[], &[]);
        let bear = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
        baylee_engine::resolve::gain_control(&mut e.state, &[(bear, lk::P0)]);
        e.state.invalidate_projections();
        e.sync_static_effects_for_tests();
        e.refresh_offer();
        let was = e.state.object(bear).unwrap().version;
        let attacker = lk::obj(&e, lk::P0, photon);
        assert!(lk::attackers_offered(&mut e).contains(&attacker));
        e.apply(
            lk::P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(attacker, Defender::Player(lk::P1))],
            },
        )
        .unwrap();
        lk::aim(&mut e, &[bear], &[]);
        lk::go_on(&mut e);
        let back = e.state.object(bear).unwrap();
        assert_ne!(back.version, was);
        assert_eq!(back.zone, Zone::Battlefield);
        assert_eq!(back.controller, if revision == 8 { lk::P0 } else { lk::P1 });
    }
}
