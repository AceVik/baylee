//! `cards/artifacts/equipment/mv_12/excalibur_sword_of_eden.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn excalibur() -> CardIndex {
    card_index("9fb6bd72-031b-40a1-83c5-8a1c82f84e12")
}

/// "This spell costs {X} less to cast, where X is the total mana value of
/// historic permanents you control." Ours: Jasmine Boreal (legendary, 5),
/// Millstone (artifact, 2) and Bonesplitter (artifact, 1) make 8; Grizzly
/// Bears (2) is not historic, and their Millstone is not ours. {12} - 8 = {4}.
#[test]
fn excalibur_costs_less_by_the_mana_value_of_your_historic_permanents() {
    let mut e = lk::game(
        SEED,
        &[
            index::JASMINE_BOREAL,
            index::MILLSTONE,
            index::BONESPLITTER,
            index::GRIZZLY_BEARS,
        ],
        &[index::MILLSTONE],
        &[excalibur()],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    assert!(
        !lk::castable(&e, lk::P0, excalibur()),
        "three is not enough: neither the Bears nor their Millstone count"
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    assert!(lk::castable(&e, lk::P0, excalibur()), "four is");
    cast_with_floating(&mut e, lk::P0, excalibur());
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P0, excalibur()).is_some());
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "it cost exactly {{4}}");
}

/// "Equipped creature gets +10/+0 and has vigilance." "Equip legendary
/// creature {2}"
#[test]
fn excalibur_equips_only_a_legendary_creature_and_makes_it_a_vigilant_giant() {
    let mut e = lk::game(
        SEED,
        &[excalibur(), index::JASMINE_BOREAL, index::GRIZZLY_BEARS],
        &[],
        &[],
        &[],
    );
    let jasmine = lk::obj(&e, lk::P0, index::JASMINE_BOREAL);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let sword = lk::obj(&e, lk::P0, excalibur());
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, excalibur(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("equip targets, got {:?}", e.pending())
    };
    assert!(
        options.contains(&jasmine),
        "a legendary creature: {options:?}"
    );
    assert!(
        !options.contains(&bears),
        "not a nonlegendary one: {options:?}"
    );
    lk::aim(&mut e, &[jasmine], &[]);
    lk::settle(&mut e);
    assert_eq!(
        e.state().object(sword).and_then(|o| o.attached_to),
        Some(jasmine)
    );
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "Equip {{2}}");
    assert_eq!(pt(&e, jasmine), (14, 5), "+10/+0");
    assert_eq!(pt(&e, bears), (2, 2));

    lk::attack(&mut e, &[jasmine, bears]);
    assert!(!lk::tapped(&e, jasmine), "vigilance");
    assert!(lk::tapped(&e, bears));
}
