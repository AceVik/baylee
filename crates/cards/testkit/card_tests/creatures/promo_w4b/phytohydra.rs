//! `crates/cards/sets/2005/src/rav/phytohydra.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn phytohydra() -> CardIndex {
    card_index("4f5a7b65-b7f4-4bad-acfd-35edfb8f86a7")
}

/// Phytohydra ({2}{G}{W}{W} 1/1 Plant Hydra):
/// "If damage would be dealt to this creature, put that many +1/+1 counters
/// on it instead."
#[test]
fn phytohydra_replaces_noncombat_and_combat_damage_with_p1p1_counters() {
    let mut e = lk::game(
        SEED,
        &[phytohydra()],
        &[index::HILL_GIANT],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let hydra = lk::obj(&e, lk::P0, phytohydra());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    // 3 noncombat damage from Lightning Bolt -> 3 +1/+1 counters instead (4/4, 0 damage).
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[hydra], &[]);
    assert_eq!(lk::zone_of(&e, hydra), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, hydra), 0);
    assert_eq!(counters_on(&e, hydra, CounterKind::P1P1), 3);
    assert_eq!(pt(&e, hydra), (4, 4));

    // Combat against 3/3 Hill Giant -> kills Giant and turns its 3 combat damage into 3 counters.
    let offer = lk::attack(&mut e, &[hydra]);
    assert!(lk::may_block(&offer, giant, hydra));
    lk::block(&mut e, &[(giant, hydra)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, hydra), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, hydra), 0);
    assert_eq!(counters_on(&e, hydra, CounterKind::P1P1), 6);
    assert_eq!(pt(&e, hydra), (7, 7));
}
