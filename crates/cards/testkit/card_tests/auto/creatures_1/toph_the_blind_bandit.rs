use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{
    ASHAYA_SOUL_OF_THE_WILD, BEAST_WITHIN, FOREST, GRIZZLY_BEARS, ISLAND, MOUNTAIN,
};

#[test]
fn toph_defines_power_in_hand_on_the_stack_and_after_earthbend() {
    let toph = card_index("2ce20f43-9357-448f-bb40-7315feb08433");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[FOREST, ISLAND, GRIZZLY_BEARS],
        &[MOUNTAIN],
        &[toph, BEAST_WITHIN, BEAST_WITHIN, ASHAYA_SOUL_OF_THE_WILD],
        &[],
    );
    let subject = in_hand(&engine, p0, toph).unwrap();
    let forest = lk::obj(&engine, p0, FOREST);
    let island = lk::obj(&engine, p0, ISLAND);
    let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
    let opposing_land = lk::obj(&engine, p1, MOUNTAIN);
    let state = engine.dev_state_mut(p0).unwrap();
    for (id, kind, count) in [
        (forest, CounterKind::P1P1, 2),
        (island, CounterKind::Charge, 6),
        (bear, CounterKind::P1P1, 9),
        (opposing_land, CounterKind::P1P1, 5),
    ] {
        state.object_mut(id).unwrap().counters.set(kind, count);
    }
    state.invalidate_projections();
    state.refresh_characteristics();
    assert_eq!(pt(&engine, subject), (2, 3));

    let cost = [(ManaColor::Green, 1), (ManaColor::Colorless, 2)];
    lk::float(&mut engine, p0, &cost);
    cast_with_floating(&mut engine, p0, toph);
    assert_eq!(lk::zone_of(&engine, subject), Zone::Stack);
    assert_eq!(pt(&engine, subject), (2, 3));
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = engine.pending() else {
        unreachable!();
    };
    assert!(options.contains(&island));
    assert!(!options.contains(&opposing_land));
    lk::aim(&mut engine, &[island], &[]);
    lk::settle(&mut engine);
    assert_eq!(pt(&engine, island), (2, 2));
    assert!(keywords(&engine, island).contains(KeywordSet::HASTE));
    assert_eq!(pt(&engine, subject), (4, 3));

    lk::float(&mut engine, p0, &cost);
    lk::cast_at(&mut engine, p0, BEAST_WITHIN, &[island], &[]);
    assert_eq!(on_battlefield(&engine, p0, ISLAND), Some(island));
    assert!(lk::tapped(&engine, island));
    assert_eq!(pt(&engine, subject), (2, 3));

    let state = engine.dev_state_mut(p0).unwrap();
    state
        .object_mut(subject)
        .unwrap()
        .counters
        .set(CounterKind::P1P1, 1);
    state.invalidate_projections();
    state.refresh_characteristics();
    assert_eq!(pt(&engine, subject), (3, 4));

    lk::float(
        &mut engine,
        p0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut engine, p0, ASHAYA_SOUL_OF_THE_WILD);
    lk::settle(&mut engine);
    assert_eq!(pt(&engine, subject), (13, 4));

    lk::float(&mut engine, p0, &cost);
    lk::cast_at(&mut engine, p0, BEAST_WITHIN, &[subject], &[]);
    assert_eq!(in_graveyard(&engine, p0, toph), Some(subject));
    assert_eq!(pt(&engine, subject), (11, 3));
}
