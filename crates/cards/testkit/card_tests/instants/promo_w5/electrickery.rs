//! `sets/2012/src/rtr/electrickery.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn electrickery() -> CardIndex {
    card_index("99fd4b51-1698-4168-9366-a6ea2df22361")
}

/// Electrickery (`99fd4b51-1698-4168-9366-a6ea2df22361`) — {R} Instant (Overload {1}{R}):
/// "Electrickery deals 1 damage to target creature you don't control." / Overload deals 1 damage
/// to each creature you don't control.
#[test]
fn electrickery_pings_one_or_all_opposing_creatures_when_overloaded() {
    let mut e = lk::game(
        SEED,
        &[index::LLANOWAR_ELVES],
        &[
            index::ZEPHYR_SPRITE,
            index::SAVANNAH_LIONS,
            index::HILL_GIANT,
        ],
        &[electrickery(), electrickery()],
        &[],
    );
    let elves = lk::obj(&e, P0, index::LLANOWAR_ELVES);
    let sprite = lk::obj(&e, P1, index::ZEPHYR_SPRITE);
    let lions = lk::obj(&e, P1, index::SAVANNAH_LIONS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    // Normal mode ({R}): kills Sprite only.
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_modal(&mut e, P0, electrickery(), 0, 0, &[sprite], &[]);
    assert_eq!(lk::zone_of(&e, sprite), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, lions), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, giant), 0);

    // Overload ({1}{R}): kills Lions, pings Giant, spares P0's 1/1 Elves.
    lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    lk::cast_modal(&mut e, P0, electrickery(), 1, 0, &[], &[]);
    assert_eq!(lk::zone_of(&e, lions), Zone::Graveyard);
    assert_eq!(lk::damage_on(&e, giant), 1);
    assert_eq!(lk::zone_of(&e, elves), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, elves), 0);
}
