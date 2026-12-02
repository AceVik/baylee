//! `crates/cards/sets/2004/src/chk/kumano_master_yamabushi.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kumano_master_yamabushi() -> CardIndex {
    card_index("6d776c7b-4ca1-48cd-88c7-dfbbe5a56a0b")
}

/// Kumano, Master Yamabushi ({3}{R}{R} 4/4 Legendary Human Shaman):
/// "{1}{R}: Kumano deals 1 damage to any target."
/// "If a creature dealt damage by Kumano this turn would die, exile it
/// instead."
#[test]
fn kumano_master_yamabushi_pings_any_target_and_exiles_creatures_it_damaged() {
    let mut e = lk::game(
        SEED,
        &[kumano_master_yamabushi()],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    // Ping P1 for 1 damage, then ping 2/2 Bears twice -> Bears is exiled instead of dying.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 4), (ManaColor::Colorless, 3)],
    );
    lk::use_ability(&mut e, lk::P0, kumano_master_yamabushi(), 0, &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 19);

    lk::use_ability(&mut e, lk::P0, kumano_master_yamabushi(), 0, &[bears], &[]);
    lk::use_ability(&mut e, lk::P0, kumano_master_yamabushi(), 0, &[bears], &[]);
    assert_eq!(
        lk::zone_of(&e, bears),
        Zone::Exile,
        "creature dealt damage by Kumano this turn is exiled instead of dying"
    );

    // Control: undamaged Hill Giant killed by Lightning Bolt goes to graveyard normally.
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[giant], &[]);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
}
