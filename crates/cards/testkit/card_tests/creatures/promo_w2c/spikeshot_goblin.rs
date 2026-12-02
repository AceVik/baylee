//! `cards/creatures/mrd/spikeshot_goblin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn spikeshot_goblin() -> CardIndex {
    card_index("3cbd4c8e-fe3f-4a7c-90a5-7bc656d7bb10")
}

/// Spikeshot Goblin ({2}{R} 1/2 Goblin Shaman):
/// "{R}, {T}: This creature deals damage equal to its power to any target."
#[test]
fn spikeshot_goblin_deals_damage_equal_to_current_power() {
    let mut e = lk::game(
        SEED,
        &[spikeshot_goblin()],
        &[grizzly_bears()],
        &[giant_growth()],
        &[],
    );
    let goblin = lk::obj(&e, lk::P0, spikeshot_goblin());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, goblin), (1, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, lk::P0, giant_growth(), &[goblin], &[]);
    assert_eq!(pt(&e, goblin), (4, 5));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    activate(&mut e, lk::P0, spikeshot_goblin(), 0);
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, goblin));
    assert_eq!(lk::life(&e, lk::P1), 16);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(pt(&e, goblin), (1, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    activate(&mut e, lk::P0, spikeshot_goblin(), 0);
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::damage_on(&e, bears), 1);
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
}
