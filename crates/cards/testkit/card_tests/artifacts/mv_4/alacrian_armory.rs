//! Alacrian Armory: a Mount saddled or a Vehicle crewed by nobody, each
//! combat.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::object::Rider;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3fa2d51c-d549-4287-ac3b-76bc72bcd8bc")
}

/// "Creatures you control get +0/+1 and have vigilance. At the beginning of
/// combat on your turn, choose up to one target Mount or Vehicle you control.
/// Until end of turn, that permanent becomes saddled if it's a Mount and becomes
/// an artifact creature if it's a Vehicle."
#[test]
fn a_mount_is_saddled_and_a_vehicle_moves() {
    let (ghoda, skiff) = (index::GILDED_GHODA, index::SKY_SKIFF);
    for (chosen, treasures) in [(ghoda, 1), (skiff, 0)] {
        let mut e = kit::game_now(SEED, &[card(), ghoda, skiff], &[skiff], &[], &[]);
        let id = kit::obj(&e, P0, chosen);
        let offered = pass_until_targets(&mut e, P0);
        assert_eq!(offered.len(), 2, "both of yours, and not theirs");
        kit::aim(&mut e, &[id], &[]);
        kit::settle(&mut e);
        kit::attack(&mut e, &[id]);
        kit::block(&mut e, &[]);
        assert_eq!(tokens_of(&e, P0).len(), treasures, "saddled as it attacked");
        assert!(!kit::tapped(&e, id), "vigilance");
        kit::through_combat(&mut e);
        assert!(kit::life(&e, P1) < 20);
        pass_until(&mut e, |e| e.state().turn.active == P1);
        assert!(
            !e.state()
                .object(id)
                .unwrap()
                .riders
                .contains(&Rider::Saddled)
        );
    }
}
