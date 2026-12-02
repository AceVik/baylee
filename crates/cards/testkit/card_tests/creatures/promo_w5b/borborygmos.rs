//! `crates/cards/sets/2006/src/gpt/borborygmos.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn borborygmos() -> CardIndex {
    card_index("9ab0820b-4f5f-47b3-8fa9-43f802aed275")
}

/// Borborygmos ({3}{R}{R}{G}{G} 6/7 Legendary Cyclops):
/// "Trample."
/// "Whenever Borborygmos deals combat damage to a player, put a +1/+1 counter
/// on each creature you control."
#[test]
fn borborygmos_tramples_and_puts_p1p1_counters_on_your_creatures() {
    let mut e = lk::game(
        SEED,
        &[borborygmos(), index::GRIZZLY_BEARS],
        &[index::MERFOLK_OF_THE_PEARL_TRIDENT, index::HILL_GIANT],
        &[],
        &[],
    );
    let borbo = lk::obj(&e, lk::P0, borborygmos());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let merfolk = lk::obj(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    let offer = lk::attack(&mut e, &[borbo]);
    assert!(lk::may_block(&offer, merfolk, borbo));
    lk::block(&mut e, &[(merfolk, borbo)]);
    lk::through_combat(&mut e);

    // 6/7 Trample blocked by 1/1 Merfolk deals 5 damage to P1 -> triggers +1/+1 counter to team.
    assert_eq!(lk::zone_of(&e, merfolk), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P1), 15);
    assert_eq!(counters_on(&e, borbo, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, borbo), (7, 8));
    assert_eq!(pt(&e, bears), (3, 3));
    assert_eq!(
        counters_on(&e, giant, CounterKind::P1P1),
        0,
        "opponent's creatures receive no counter"
    );
}
