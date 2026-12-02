//! `cards/2005/src/sok/barrel_down_sokenzan.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "d9ecb346-7745-4106-a3e1-c467a3b91ec7"
fn barrel_down_sokenzan() -> CardIndex {
    card_index("d9ecb346-7745-4106-a3e1-c467a3b91ec7")
}

/// Barrel Down Sokenzan ({2}{R}, Sweep): returns any number of controlled
/// Mountains to hand (never offering non-Mountains) and deals twice that much
/// damage to target creature.
#[test]
fn barrel_down_sokenzan_sweeps_mountains_for_double_damage() {
    let mut engine = lk::game(
        SEED,
        &[
            index::MOUNTAIN,
            index::MOUNTAIN,
            index::MOUNTAIN,
            index::FOREST,
        ],
        &[index::OBSIANUS_GOLEM],
        &[barrel_down_sokenzan()],
        &[],
    );
    let mountains = all_on_battlefield(&engine, P0, index::MOUNTAIN);
    assert_eq!(mountains.len(), 3);
    let forest_id = lk::obj(&engine, P0, index::FOREST);
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut engine, P0, barrel_down_sokenzan());
    lk::aim(&mut engine, &[golem], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((min, max), (0, 3));
    assert!(!options.contains(&forest_id), "only Mountains may be swept");
    choose_objects(&mut engine, &[mountains[0], mountains[1]]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, mountains[0]), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, mountains[1]), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, mountains[2]), Zone::Battlefield);
    assert_eq!(lk::damage_on(&engine, golem), 4, "2 Mountains -> 4 damage");
}

/// Returning zero Mountains deals zero damage.
#[test]
fn barrel_down_sokenzan_zero_mountains_deals_zero() {
    let mut engine = lk::game(
        SEED,
        &[index::MOUNTAIN],
        &[index::GRIZZLY_BEARS],
        &[barrel_down_sokenzan()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut engine, P0, barrel_down_sokenzan());
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut engine, &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, bears), Zone::Battlefield);
    assert_eq!(lk::damage_on(&engine, bears), 0);
}
