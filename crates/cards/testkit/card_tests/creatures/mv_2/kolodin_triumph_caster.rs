//! Kolodin, Triumph Caster: Mounts and Vehicles go to work the turn they
//! come.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("45682055-d02a-450c-a41d-aa67162ff015")
}

/// "Mounts and Vehicles you control have haste. Whenever a Mount you control
/// enters, it becomes saddled until end of turn. Whenever a Vehicle you control
/// enters, it becomes an artifact creature until end of turn."
#[test]
fn both_kinds_attack_the_turn_they_enter() {
    let (ghoda, skiff) = (index::GILDED_GHODA, index::SKY_SKIFF);
    let mut e = kit::game_now(SEED, &[card()], &[], &[ghoda, skiff], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    kit::cast_at(&mut e, P0, ghoda, &[], &[]);
    kit::cast_at(&mut e, P0, skiff, &[], &[]);
    let (mount, vehicle) = (kit::obj(&e, P0, ghoda), kit::obj(&e, P0, skiff));
    kit::attack(&mut e, &[mount, vehicle]);
    kit::block(&mut e, &[]);
    assert_eq!(
        tokens_of(&e, P0).len(),
        1,
        "saddled as it attacked: a Treasure"
    );
    kit::next_main(&mut e, P0);
    let able = kit::attackers_offered(&mut e);
    assert!(
        able.contains(&mount) && !able.contains(&vehicle),
        "only that turn"
    );
}
