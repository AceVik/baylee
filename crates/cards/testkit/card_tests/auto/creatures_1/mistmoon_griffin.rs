use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{GRIZZLY_BEARS, HILL_GIANT, LIGHTNING_BOLT};

#[test]
fn mistmoon_griffin_exiles_itself_then_returns_the_controllers_top_creature_card() {
    let griffin = card_index("7fe9d30f-c778-4769-a3ae-3cb48cd23e07");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[griffin],
        &[],
        &[LIGHTNING_BOLT, GRIZZLY_BEARS],
        &[GRIZZLY_BEARS, HILL_GIANT, forest()],
    );
    let source = lk::obj(&engine, p0, griffin);
    engine
        .dev_state_mut(p0)
        .unwrap()
        .object_mut(source)
        .unwrap()
        .set_controller(p1);
    engine.refresh_offer();
    let wrong_graveyard = hand_to_graveyard(&mut engine, p0, GRIZZLY_BEARS);
    let lower_creature = hand_to_graveyard(&mut engine, p1, GRIZZLY_BEARS);
    let top_creature = hand_to_graveyard(&mut engine, p1, HILL_GIANT);
    let noncreature = hand_to_graveyard(&mut engine, p1, forest());

    lk::float(&mut engine, p0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, p0, LIGHTNING_BOLT, &[source], &[]);

    let state = engine.state();
    assert!(state.zones.contains(source, ZoneLocation::Exile(p0)));
    assert!(
        state
            .zones
            .contains(wrong_graveyard, ZoneLocation::Graveyard(p0))
    );
    assert!(
        state
            .zones
            .contains(lower_creature, ZoneLocation::Graveyard(p1))
    );
    assert!(
        state
            .zones
            .contains(noncreature, ZoneLocation::Graveyard(p1))
    );
    assert_eq!(on_battlefield(&engine, p1, HILL_GIANT), Some(top_creature));
}
