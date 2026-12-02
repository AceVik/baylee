//! `cards/2005/src/sok/plow_through_reito.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "e04f151a-66bb-4bc3-a625-91cd23cb1b18"
fn plow_through_reito() -> CardIndex {
    card_index("e04f151a-66bb-4bc3-a625-91cd23cb1b18")
}

/// Plow Through Reito ({1}{W}, Sweep): returns any number of controlled Plains
/// to hand (excluding non-Plains) and gives target creature +1/+1 until end of
/// turn for each Plains returned.
#[test]
fn plow_through_reito_sweeps_plains_to_pump_target_creature() {
    let mut engine = lk::game(
        SEED,
        &[
            index::PLAINS,
            index::PLAINS,
            index::PLAINS,
            index::FOREST,
            index::GRIZZLY_BEARS,
        ],
        &[],
        &[plow_through_reito()],
        &[],
    );
    let plains_ids = all_on_battlefield(&engine, P0, index::PLAINS);
    assert_eq!(plains_ids.len(), 3);
    let forest_id = lk::obj(&engine, P0, index::FOREST);
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, P0, plow_through_reito());
    lk::aim(&mut engine, &[bears], &[]);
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
    assert!(!options.contains(&forest_id), "only Plains may be returned");
    choose_objects(&mut engine, &[plains_ids[0], plains_ids[1]]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, plains_ids[0]), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, plains_ids[1]), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, plains_ids[2]), Zone::Battlefield);
    assert_eq!(pt(&engine, bears), (4, 4), "2 Plains returned -> +2/+2");

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2), "pump expires at end of turn");
}
