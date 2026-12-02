//! `cards/sets/2001/src/apc/shimmering_mirage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::generated::subtypes::land;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "d1720ddc-d6ad-4d78-8dd7-29539bbb73da"
fn shimmering_mirage() -> CardIndex {
    card_index("d1720ddc-d6ad-4d78-8dd7-29539bbb73da")
}

/// `Shimmering Mirage` ({1}{U}): changes target land into the chosen basic land
/// type until end of turn (replacing its prior land type and intrinsic mana)
/// and draws a card.
#[test]
fn shimmering_mirage_changes_basic_land_type_until_eot_and_draws() {
    let mut engine = lk::game(SEED, &[index::SWAMP], &[], &[shimmering_mirage()], &[]);
    let target_land = lk::obj(&engine, P0, index::SWAMP);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P0, shimmering_mirage());
    lk::aim(&mut engine, &[target_land], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });

    let Pending::ChooseSubtype { player, options } = engine.pending().clone() else {
        panic!(
            "expected basic land type prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, P0);
    assert_eq!(options.len(), 5, "all five basic land types are offered");
    assert!(options.contains(&land::ISLAND));
    engine
        .apply(P0, PlayerAction::ChooseSubtype(land::ISLAND))
        .unwrap();
    lk::settle(&mut engine);

    let subtypes = &engine
        .state()
        .object(target_land)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(subtypes.contains(land::ISLAND));
    assert!(
        !subtypes.contains(land::SWAMP),
        "CR 305.7: old basic land type is replaced"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).len(),
        1,
        "caster drew a card"
    );

    engine
        .apply(
            P0,
            PlayerAction::ActivateManaAbility {
                source: target_land,
            },
        )
        .unwrap();
    assert_eq!(lk::pool_of(&engine, P0, ManaColor::Blue), 1);
    assert_eq!(lk::pool_of(&engine, P0, ManaColor::Black), 0);

    reach_their_main_phase(&mut engine, P1);
    let subtypes = &engine
        .state()
        .object(target_land)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(subtypes.contains(land::SWAMP));
    assert!(
        !subtypes.contains(land::ISLAND),
        "land type change wears off at end of turn"
    );
}
