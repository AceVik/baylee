//! `crates/cards/sets/2004/src/chk/kiku_night_s_flower.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kiku_night_s_flower() -> CardIndex {
    card_index("98d68954-bffe-460e-ab83-6a4bbb59cc13")
}

/// Kiku, Night's Flower ({B}{B} 1/1 Legendary Human Assassin):
/// "{2}{B}{B}, {T}: Target creature deals damage to itself equal to its power."
#[test]
fn kiku_night_s_flower_makes_target_creature_damage_itself_equal_to_power() {
    let mut e = lk::game(
        SEED,
        &[kiku_night_s_flower()],
        &[index::HILL_GIANT, index::LEATHERBACK_BALOTH],
        &[],
        &[],
    );
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let baloth = lk::obj(&e, lk::P1, index::LEATHERBACK_BALOTH);

    // 3/3 Hill Giant deals 3 damage to itself -> dies.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 2)],
    );
    lk::use_ability(&mut e, lk::P0, kiku_night_s_flower(), 0, &[giant], &[]);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);

    // Next turn, 4/5 Leatherback Baloth deals 4 damage to itself -> survives with 4 marked.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 2)],
    );
    lk::use_ability(&mut e, lk::P0, kiku_night_s_flower(), 0, &[baloth], &[]);
    assert_eq!(lk::zone_of(&e, baloth), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, baloth), 4);
}
