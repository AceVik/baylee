//! `crates/cards/sets/2004/src/chk/frostwielder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn frostwielder() -> CardIndex {
    card_index("f895ec2e-7481-4280-a5c0-38b58c440faf")
}

/// Frostwielder ({2}{R}{R} 1/2 Human Shaman):
/// "{T}: This creature deals 1 damage to any target."
/// "If a creature dealt damage by this creature this turn would die, exile it
/// instead."
#[test]
fn frostwielder_pings_and_exiles_damaged_creature_when_it_dies() {
    let mut e = lk::game(
        SEED,
        &[frostwielder()],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::LIGHTNING_BOLT, index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    // Ping Grizzly Bears for 1 damage.
    lk::use_ability(&mut e, lk::P0, frostwielder(), 0, &[bears], &[]);
    assert_eq!(lk::damage_on(&e, bears), 1);

    // Finish Bears with Lightning Bolt -> exiled instead of going to graveyard.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[bears], &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Exile);

    // Control: Hill Giant was never damaged by Frostwielder -> dies to graveyard normally.
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[giant], &[]);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
}
