use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

#[test]
fn royal_herbalist_exiles_the_top_card_as_a_cost() {
    let herbalist_card = card_index("b3baf498-3be7-4a22-8fed-806d8d8ac748");
    let mut engine = lk::game(
        SEED,
        &[
            herbalist_card,
            plains(),
            plains(),
            plains(),
            plains(),
            plains(),
            plains(),
        ],
        &[island()],
        &[],
        &[index::STIFLE],
    );
    let herbalist = lk::obj(&engine, lk::P0, herbalist_card);
    let library = engine.state().zones.list(ZoneLocation::Library(lk::P0));
    let top = library[library.len() - 1];
    let next = library[library.len() - 2];

    tap_all_mana(&mut engine, lk::P0);
    kit::activate_object(&mut engine, lk::P0, herbalist, 0);
    assert_eq!(lk::zone_of(&engine, top), Zone::Exile);
    assert_eq!(lk::pool_total(&engine, lk::P0), 4);
    assert_eq!(lk::life(&engine, lk::P0), 20);
    let ability = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .unwrap();
    engine.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, lk::P1, index::STIFLE);
    aim_at(&mut engine, lk::P1, ability);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(lk::zone_of(&engine, top), Zone::Exile);
    assert_eq!(lk::life(&engine, lk::P0), 20);

    kit::activate_object(&mut engine, lk::P0, herbalist, 0);
    assert_eq!(lk::zone_of(&engine, next), Zone::Exile);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(lk::life(&engine, lk::P0), 21);

    let remaining = library_size(&engine, lk::P0);
    seed_graveyard(&mut engine, lk::P0, remaining);
    assert_eq!(lk::pool_total(&engine, lk::P0), 2);
    assert!(kit::offered(&engine, herbalist).is_empty());
}
