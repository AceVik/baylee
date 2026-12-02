//! `cards/sets/1996/src/all/lat_nam_s_legacy.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "f885ee54-3b26-4d61-9783-3930b0e625aa"
fn lat_nam_s_legacy() -> CardIndex {
    card_index("f885ee54-3b26-4d61-9783-3930b0e625aa")
}

/// `Lat-Nam's Legacy` ({1}{U}): shuffles a card from your hand into your
/// library and draws two cards at the beginning of the next turn's upkeep.
#[test]
fn lat_nams_legacy_shuffles_hand_card_and_draws_two_next_upkeep() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[lat_nam_s_legacy(), index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[],
    );
    let bears = in_hand(&engine, P0, index::GRIZZLY_BEARS).unwrap();
    let giant = in_hand(&engine, P0, index::HILL_GIANT).unwrap();
    let lib_before = library_size(&engine, P0);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P0, lat_nam_s_legacy());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected hand card choice, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&bears) && options.contains(&giant));
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, bears), Zone::Library);
    assert!(in_hand(&engine, P0, index::HILL_GIANT).is_some());
    assert_eq!(library_size(&engine, P0), lib_before + 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).len(),
        1,
        "cards are not drawn until the next turn's upkeep"
    );

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).len(),
        3,
        "caster drew two cards at the beginning of the next turn's upkeep"
    );
}

/// If your hand is empty when `Lat-Nam's Legacy` resolves, you do not shuffle
/// a card into your library and therefore do not draw two cards next upkeep.
#[test]
fn lat_nams_legacy_does_not_draw_when_hand_is_empty() {
    let mut engine = lk::game(SEED, &[], &[], &[lat_nam_s_legacy()], &[]);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut engine, P0, lat_nam_s_legacy(), &[], &[]);

    reach_their_main_phase(&mut engine, P1);
    assert!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).is_empty(),
        "the 'If you do' condition fails with no card shuffled from hand"
    );
}
