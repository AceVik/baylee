use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{GRIZZLY_BEARS, HILL_GIANT, PLANAR_INCISION, WALL_OF_STONE};

fn store(engine: &mut Engine<RegistryLookup>, storage: ObjectId, creature: ObjectId) {
    engine
        .apply(
            lk::P0,
            PlayerAction::ActivateAbility {
                source: storage,
                ability_index: 0,
            },
        )
        .unwrap();
    aim_at(engine, lk::P0, creature);
    lk::settle(engine);
    assert_eq!(engine.state().object(creature).unwrap().zone, Zone::Exile);
}

#[test]
fn cold_storage_returns_only_its_linked_cards_under_its_activators_control() {
    let storage = card_index("e23bf6bd-bc97-425d-902a-c6b606e82b65");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[storage, storage, GRIZZLY_BEARS, HILL_GIANT],
        &[WALL_OF_STONE],
        &[],
        &[],
    );
    let first = lk::obj(&engine, p0, storage);
    let second = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            id != first
                && engine
                    .state()
                    .object(id)
                    .unwrap()
                    .card
                    .is_some_and(|card| card.index == storage)
        })
        .unwrap();
    let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
    let giant = lk::obj(&engine, p0, HILL_GIANT);
    let wall = lk::obj(&engine, p1, WALL_OF_STONE);

    engine
        .dev_state_mut(p0)
        .unwrap()
        .object_mut(wall)
        .unwrap()
        .set_controller(p0);
    lk::float(&mut engine, p0, &[(ManaColor::Colorless, 9)]);
    store(&mut engine, first, bear);
    store(&mut engine, first, wall);
    store(&mut engine, second, giant);

    engine
        .dev_state_mut(p0)
        .unwrap()
        .object_mut(first)
        .unwrap()
        .set_controller(p1);
    pass_until(&mut engine, |e| at_rest(e, p1));
    engine
        .apply(
            p1,
            PlayerAction::ActivateAbility {
                source: first,
                ability_index: 1,
            },
        )
        .unwrap();
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p0))
            .contains(&first)
    );
    lk::settle(&mut engine);

    assert_eq!(on_battlefield(&engine, p1, GRIZZLY_BEARS), Some(bear));
    assert_eq!(on_battlefield(&engine, p1, WALL_OF_STONE), Some(wall));
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&giant)
    );
    assert_eq!(on_battlefield(&engine, p0, storage), Some(second));
}

#[test]
fn cold_storage_return_does_not_find_a_previous_incarnations_exile() {
    let storage = card_index("e23bf6bd-bc97-425d-902a-c6b606e82b65");
    let p0 = lk::P0;
    let mut engine = lk::game(
        SEED,
        &[storage, GRIZZLY_BEARS],
        &[],
        &[PLANAR_INCISION],
        &[],
    );
    let source = lk::obj(&engine, p0, storage);
    let original_version = engine.state().object(source).unwrap().version;
    let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
    lk::float(&mut engine, p0, &[(ManaColor::Colorless, 3)]);
    store(&mut engine, source, bear);

    lk::float(
        &mut engine,
        p0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    lk::cast_at(&mut engine, p0, PLANAR_INCISION, &[source], &[]);
    assert_eq!(on_battlefield(&engine, p0, storage), Some(source));
    assert_ne!(
        engine.state().object(source).unwrap().version,
        original_version
    );
    lk::use_ability(&mut engine, p0, storage, 1, &[], &[]);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&bear)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p0))
            .contains(&source)
    );
}
