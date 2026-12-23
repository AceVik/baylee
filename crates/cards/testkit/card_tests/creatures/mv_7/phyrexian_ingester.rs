//! Phyrexian Ingester, played: it grows by the size of what it took.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ec9c35f2-6a68-45e7-a86e-9f5af9fe28fc")
}

/// Raptor Companion is 3/1.
fn after(takes: bool) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let mut e = kit::game_now(SEED, &[], &[index::RAPTOR_COMPANION], &[card()], &[]);
    let companion = kit::obj(&e, P1, index::RAPTOR_COMPANION);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 7)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[companion], &[]);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, takes);
    kit::settle(&mut e);
    let ingester = kit::obj(&e, P0, card());
    (e, ingester, companion)
}

#[test]
fn it_grows_by_power_and_toughness_apart() {
    let (mut e, ingester, companion) = after(true);
    assert_eq!(kit::zone_of(&e, companion), Zone::Exile);
    assert_eq!(pt(&e, ingester), (6, 4), "3/3 and +3/+1");
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, ingester), (6, 4), "and stays so");
}

#[test]
fn it_may_leave_the_creature_and_stay_small() {
    let (e, ingester, companion) = after(false);
    assert_eq!(kit::zone_of(&e, companion), Zone::Battlefield);
    assert_eq!(pt(&e, ingester), (3, 3));
}
