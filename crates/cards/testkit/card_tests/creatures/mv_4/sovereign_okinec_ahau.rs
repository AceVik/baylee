//! Sovereign Okinec Ahau, played: each creature by its own difference from its base power.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("087b2490-e415-44e2-a674-3b5619a0fad5")
}

#[test]
fn the_attack_doubles_what_is_above_the_base_power() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::HILL_GIANT, index::GRIZZLY_BEARS, gray_ogre()],
        &[serra_angel()],
        &[index::GIANT_GROWTH],
        &[],
    );
    let sovereign = kit::obj(&e, P0, card());
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let ogre = kit::obj(&e, P0, gray_ogre());
    let angel = kit::obj(&e, P1, serra_angel());
    kit::set_counters(&mut e, giant, CounterKind::P1P1, 2);
    kit::set_counters(&mut e, angel, CounterKind::P1P1, 2);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, index::GIANT_GROWTH, &[bears], &[]);
    kit::attack(&mut e, &[sovereign]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        counters_on(&e, giant, CounterKind::P1P1),
        4,
        "two more for two"
    );
    assert_eq!(
        counters_on(&e, bears, CounterKind::P1P1),
        3,
        "Giant Growth counts too"
    );
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 0);
    assert_eq!(counters_on(&e, sovereign, CounterKind::P1P1), 0);
    assert_eq!(
        counters_on(&e, angel, CounterKind::P1P1),
        2,
        "creatures you control"
    );
}

/// CR 208.4b: a set size is the base; a creature below its base gets nothing.
#[test]
fn a_smaller_creature_gets_none() {
    let mut e = kit::game_now(SEED, &[card(), gray_ogre()], &[], &[], &[]);
    let sovereign = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::set_counters(&mut e, ogre, CounterKind::M1M1, 1);
    kit::attack(&mut e, &[sovereign]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, ogre), (1, 1));
}
