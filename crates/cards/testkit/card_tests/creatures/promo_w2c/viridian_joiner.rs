//! `cards/creatures/mrd/viridian_joiner.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn viridian_joiner() -> CardIndex {
    card_index("84244aa6-11be-4940-b102-e029f955fc9a")
}

/// Viridian Joiner ({2}{G} 1/2 Elf Druid):
/// "{T}: Add an amount of {G} equal to this creature's power."
#[test]
fn viridian_joiner_adds_green_mana_equal_to_current_power() {
    let mut e = lk::game(SEED, &[viridian_joiner()], &[], &[giant_growth()], &[]);
    let joiner = lk::obj(&e, lk::P0, viridian_joiner());
    assert_eq!(pt(&e, joiner), (1, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, lk::P0, giant_growth(), &[joiner], &[]);
    assert_eq!(pt(&e, joiner), (4, 5));

    activate(&mut e, lk::P0, viridian_joiner(), 0);
    assert!(lk::tapped(&e, joiner));
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Green), 4);
}
