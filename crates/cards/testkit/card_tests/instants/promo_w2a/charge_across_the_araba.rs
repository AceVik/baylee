//! `cards/2005/src/sok/charge_across_the_araba.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "cd76e1a4-d6ff-419a-a881-1b77eb6ae581"
fn charge_across_the_araba() -> CardIndex {
    card_index("cd76e1a4-d6ff-419a-a881-1b77eb6ae581")
}

/// Charge Across the Araba ({4}{W}, Sweep): returns any number of controlled
/// Plains to hand and gives creatures you control +1/+1 until end of turn for
/// each Plains returned, leaving opponents' creatures unchanged.
#[test]
fn charge_across_the_araba_sweeps_plains_and_pumps_your_creatures() {
    let mut engine = lk::game(
        SEED,
        &[
            index::PLAINS,
            index::PLAINS,
            index::FOREST,
            index::GRIZZLY_BEARS,
            index::SAVANNAH_LIONS,
        ],
        &[index::HILL_GIANT],
        &[charge_across_the_araba()],
        &[],
    );
    let plains_ids = all_on_battlefield(&engine, P0, index::PLAINS);
    assert_eq!(plains_ids.len(), 2);
    let forest_id = lk::obj(&engine, P0, index::FOREST);
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut engine, P0, charge_across_the_araba());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((min, max), (0, 2));
    assert!(!options.contains(&forest_id), "only Plains may be swept");
    choose_objects(&mut engine, &plains_ids);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, plains_ids[0]), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, plains_ids[1]), Zone::Hand);
    assert_eq!(pt(&engine, bears), (4, 4), "2/2 + 2/+2");
    assert_eq!(pt(&engine, lions), (4, 3), "2/1 + 2/+2");
    assert_eq!(pt(&engine, giant), (3, 3), "opponent's creature unaffected");

    // Effect expires at end of turn.
    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, lions), (2, 1));
}
