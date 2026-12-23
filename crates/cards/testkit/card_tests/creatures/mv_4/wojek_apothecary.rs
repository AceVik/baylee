//! Wojek Apothecary: a shield of one for the target and each creature sharing
//! a color with it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("23ea480c-99e3-4cbf-8d24-9ea92230f57b")
}

/// "{T}: Prevent the next 1 damage that would be dealt to target creature and
/// each other creature that shares a color with it this turn."
#[test]
fn every_creature_of_the_targets_color_is_spared_one_damage() {
    let (giant, ogre, spider) = (index::HILL_GIANT, index::GRAY_OGRE, index::GIANT_SPIDER);
    let bolt = index::LIGHTNING_BOLT;
    let board = [card(), giant, spider];
    let mut e = kit::game_now(SEED, &board, &[giant, ogre], &[bolt, bolt, bolt], &[]);
    let target = kit::obj(&e, P0, giant);
    let kin = kit::obj(&e, P1, giant);
    let other = kit::obj(&e, P0, spider);
    kit::use_ability(&mut e, P0, card(), 0, &[target], &[]);
    for (creature, damage) in [(target, 2), (kin, 2), (other, 3)] {
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        kit::cast_at(&mut e, P0, bolt, &[creature], &[]);
        assert_eq!(kit::damage_on(&e, creature), damage);
    }
}
