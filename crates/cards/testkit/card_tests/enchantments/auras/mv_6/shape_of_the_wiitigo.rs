//! Shape of the Wiitigo: grows while it fights and shrinks while it does not.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("16950554-0e39-4705-aab4-7a8734771844")
}

/// Six counters, a seventh for the attack, and one off for the round without.
#[test]
fn it_grows_by_fighting() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
    let host = kit::obj(&e, P0, bears);
    kit::cast_at(&mut e, P0, card(), &[host], &[]);
    assert_eq!(pt(&e, host), (8, 8));
    kit::attack(&mut e, &[host]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, host), (9, 9), "it attacked");
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, host), (8, 8), "it did not");
}
