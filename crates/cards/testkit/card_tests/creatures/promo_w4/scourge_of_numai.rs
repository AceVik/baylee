//! `cards/creatures/promo_w4/scourge_of_numai.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn scourge_of_numai() -> CardIndex {
    card_index("540d1878-7afe-48a5-8b40-3dd1b06a024a")
}

/// Scourge of Numai ({3}{B} 4/4 Demon Spirit):
/// "At the beginning of your upkeep, you lose 2 life if you don't control an
/// Ogre."
#[test]
fn scourge_of_numai_costs_two_life_in_upkeep_unless_you_control_an_ogre() {
    // No Ogre controlled (opponent's Ogre does not count): lose 2 life in upkeep.
    let e_no_ogre = lk::game(
        SEED,
        &[scourge_of_numai()],
        &[index::OGRE_JAILBREAKER],
        &[],
        &[],
    );
    let scourge = lk::obj(&e_no_ogre, lk::P0, scourge_of_numai());
    assert_eq!(pt(&e_no_ogre, scourge), (4, 4));
    assert_eq!(lk::life(&e_no_ogre, lk::P0), 18);

    // You control an Ogre: no life lost in upkeep.
    let e_ogre = lk::game(
        SEED,
        &[scourge_of_numai(), index::OGRE_JAILBREAKER],
        &[],
        &[],
        &[],
    );
    assert_eq!(lk::life(&e_ogre, lk::P0), 20);
}
