//! `crates/cards/sets/2005/src/rav/coalhauler_swine.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn coalhauler_swine() -> CardIndex {
    card_index("c00f082b-787f-4f96-8356-c10d35713bc4")
}

/// Coalhauler Swine ({4}{R}{R} 4/4 Boar Beast):
/// "Whenever this creature is dealt damage, it deals that much damage to each
/// player."
#[test]
fn coalhauler_swine_reflects_damage_dealt_to_it_to_each_player() {
    let mut e = lk::game(
        SEED,
        &[coalhauler_swine()],
        &[],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let swine = lk::obj(&e, lk::P0, coalhauler_swine());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[swine], &[]);

    assert_eq!(lk::zone_of(&e, swine), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, swine), 3);
    assert_eq!(lk::life(&e, lk::P0), 17, "Swine dealt 3 to P0");
    assert_eq!(lk::life(&e, lk::P1), 17, "Swine dealt 3 to P1");
}
