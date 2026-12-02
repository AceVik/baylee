//! `cards/instants/mv_3/oona_s_grace.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "380e9992-b5d2-4fbe-a8c3-c37220846e0a"
fn oona_s_grace() -> CardIndex {
    card_index("380e9992-b5d2-4fbe-a8c3-c37220846e0a")
}

/// Oona's Grace (`{2}{U}`): cast from hand makes target player draw a card, and
/// cannot be cast from the graveyard via Retrace without a land card in hand.
#[test]
fn oona_s_grace_draws_for_target_player_and_requires_land_for_retrace() {
    let mut engine = lk::game(SEED, &[], &[], &[oona_s_grace(), index::SHOCK], &[]);
    let p1_hand_before = engine.state().zones.list(ZoneLocation::Hand(P1)).len();

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, P0, oona_s_grace());
    let Pending::ChoosePlayer { player, .. } = engine.pending().clone() else {
        panic!("expected target player prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    engine.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    lk::settle(&mut engine);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P1)).len(),
        p1_hand_before + 1,
        "target player P1 drew a card"
    );
    let gy_grace = in_graveyard(&engine, P0, oona_s_grace()).expect("Grace in graveyard");

    // With only nonland Shock in hand, Retrace is unavailable.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected priority, got {:?}", engine.pending());
    };
    assert!(
        !legal.castable.contains(&gy_grace),
        "Retrace requires a land card in hand to discard"
    );
}

/// Oona's Grace (`{2}{U}`, Retrace): castable repeatedly from the graveyard by
/// discarding a land card (excluding nonlands), returning to the graveyard on
/// resolution instead of exiling.
#[test]
fn oona_s_grace_retraces_repeatedly_by_discarding_lands() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[oona_s_grace(), index::ISLAND, index::ISLAND, index::SHOCK],
        &[],
    );
    let gy_grace = hand_to_graveyard(&mut engine, P0, oona_s_grace());
    let shock_id = in_hand(&engine, P0, index::SHOCK).expect("Shock in hand");
    let islands: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(P0))
        .iter()
        .copied()
        .filter(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == index::ISLAND))
        })
        .collect();
    assert_eq!(islands.len(), 2);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 6)]);
    assert!(matches!(
        engine.pending(),
        Pending::Priority { legal, .. } if legal
            .cast_ways
            .iter()
            .any(|(id, w)| *id == gy_grace && w.kind == CastModeKind::Retrace)
    ));

    // Retrace #1 targeting P0, discarding Island #1 (nonland Shock excluded).
    let p0_lib_before = library_size(&engine, P0);
    engine
        .apply(P0, PlayerAction::CastSpell { card: gy_grace })
        .unwrap();
    engine.apply(P0, PlayerAction::ChoosePlayer(P0)).unwrap();
    let Pending::ChooseCards {
        options,
        prompt: ChoicePrompt::CostDiscard,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected land discard prompt, got {:?}", engine.pending());
    };
    assert!(options.contains(&islands[0]) && options.contains(&islands[1]));
    assert!(!options.contains(&shock_id), "nonland Shock excluded");
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![islands[0]],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, islands[0]), Zone::Graveyard);
    assert_eq!(library_size(&engine, P0), p0_lib_before - 1);
    assert_eq!(lk::zone_of(&engine, gy_grace), Zone::Graveyard);

    // Retrace #2 in the same turn targeting P1, discarding Island #2.
    let p1_lib_before = library_size(&engine, P1);
    engine
        .apply(P0, PlayerAction::CastSpell { card: gy_grace })
        .unwrap();
    engine.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![islands[1]],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, islands[1]), Zone::Graveyard);
    assert_eq!(library_size(&engine, P1), p1_lib_before - 1);
    assert_eq!(lk::zone_of(&engine, gy_grace), Zone::Graveyard);
}
