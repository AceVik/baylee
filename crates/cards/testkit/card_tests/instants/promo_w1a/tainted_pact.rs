//! `cards/sets/2001/src/ody/tainted_pact.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);

// oracle_id = "1a85ba2b-ae10-4917-954a-7709b75a9740"
fn tainted_pact() -> CardIndex {
    card_index("1a85ba2b-ae10-4917-954a-7709b75a9740")
}

/// `Tainted Pact` ({1}{B}): exiles top cards one by one and offers each unique
/// card to put into your hand, stopping once you take one.
#[test]
fn tainted_pact_exiles_until_player_puts_card_into_hand() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[tainted_pact(), index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[],
    );
    let second = hand_to_library_top(&mut engine, P0, index::GRIZZLY_BEARS);
    let first = hand_to_library_top(&mut engine, P0, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut engine, P0, tainted_pact());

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
        panic!(
            "expected first Tainted Pact choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, P0);
    assert_eq!((min, max), (0, 1));
    assert_eq!(options, vec![first]);
    assert_eq!(lk::zone_of(&engine, first), Zone::Exile);
    engine
        .apply(P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected second Tainted Pact choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, P0);
    assert_eq!((min, max), (0, 1));
    assert_eq!(options, vec![second]);
    assert_eq!(lk::zone_of(&engine, second), Zone::Exile);
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![second],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, first), Zone::Exile);
    assert_eq!(lk::zone_of(&engine, second), Zone::Hand);
    assert!(in_hand(&engine, P0, index::GRIZZLY_BEARS).is_some());
}

/// Exiling a second card with the same name as a previously exiled card ends
/// `Tainted Pact` immediately without offering it to hand.
#[test]
fn tainted_pact_stops_immediately_on_duplicate_name() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            tainted_pact(),
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
            index::GRIZZLY_BEARS,
        ],
        &[],
    );
    let third = hand_to_library_top(&mut engine, P0, index::GRIZZLY_BEARS);
    let second = hand_to_library_top(&mut engine, P0, index::HILL_GIANT);
    let first = hand_to_library_top(&mut engine, P0, index::GRIZZLY_BEARS);

    lk::float(&mut engine, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut engine, P0, tainted_pact());

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!(
            "expected second unique card choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(options, vec![second]);
    engine
        .apply(P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, first), Zone::Exile);
    assert_eq!(lk::zone_of(&engine, second), Zone::Exile);
    assert_eq!(
        lk::zone_of(&engine, third),
        Zone::Exile,
        "duplicate card stays exiled and terminates the loop"
    );
    assert!(engine.state().zones.list(ZoneLocation::Hand(P0)).is_empty());
}
