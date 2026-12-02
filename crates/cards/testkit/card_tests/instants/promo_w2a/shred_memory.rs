//! `cards/2005/src/rav/shred_memory.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "16cae855-d93a-445d-9cac-dbc5a7c18cb1"
fn shred_memory() -> CardIndex {
    card_index("16cae855-d93a-445d-9cac-dbc5a7c18cb1")
}

/// Shred Memory ({1}{B}): exiles up to four target cards from a single
/// graveyard, never allowing targets to be mixed across two graveyards.
#[test]
fn shred_memory_exiles_up_to_four_cards_from_a_single_graveyard() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[shred_memory(), index::OPT],
        &[
            index::FOREST,
            index::ISLAND,
            index::SWAMP,
            index::MOUNTAIN,
            index::PLAINS,
        ],
    );
    let p0_gy = hand_to_graveyard(&mut engine, P0, index::OPT);
    let p1_a = hand_to_graveyard(&mut engine, P1, index::FOREST);
    let p1_b = hand_to_graveyard(&mut engine, P1, index::ISLAND);
    let p1_c = hand_to_graveyard(&mut engine, P1, index::SWAMP);
    let p1_d = hand_to_graveyard(&mut engine, P1, index::MOUNTAIN);
    let p1_e = hand_to_graveyard(&mut engine, P1, index::PLAINS);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, P0, shred_memory());
    // Both graveyards have cards -> SameController asks which player's graveyard first.
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!(
            "expected graveyard owner choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, P0);
    assert!(options.contains(&P0) && options.contains(&P1));
    engine.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();

    let Pending::ChooseTargets {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected graveyard target choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((min, max), (0, 4));
    assert!(
        !options.contains(&p0_gy),
        "single-graveyard constraint excludes P0's graveyard"
    );
    assert_eq!(options.len(), 5);
    lk::aim(&mut engine, &[p1_a, p1_b, p1_c, p1_d], &[]);
    lk::settle(&mut engine);

    assert!(is_exiled(&engine, p1_a));
    assert!(is_exiled(&engine, p1_b));
    assert!(is_exiled(&engine, p1_c));
    assert!(is_exiled(&engine, p1_d));
    assert_eq!(lk::zone_of(&engine, p1_e), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, p0_gy), Zone::Graveyard);
}

/// Transmute {1}{B}{B}: discards Shred Memory (MV 2) and searches only for
/// cards with mana value 2.
#[test]
fn shred_memory_transmutes_for_mv_2_card() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[shred_memory(), index::GRIZZLY_BEARS, index::SOL_RING],
        &[],
    );
    let shred = in_hand(&engine, P0, shred_memory()).expect("Shred Memory in hand");
    let mv2 = hand_to_library_top(&mut engine, P0, index::GRIZZLY_BEARS);
    let mv1 = hand_to_library_top(&mut engine, P0, index::SOL_RING);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 1)],
    );
    activate_transmute(&mut engine, P0, shred);
    assert_eq!(lk::zone_of(&engine, shred), Zone::Graveyard);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&mv2), "MV 2 matches Shred Memory");
    assert!(!options.contains(&mv1), "MV 1 excluded");
    choose_objects(&mut engine, &[mv2]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, mv2), Zone::Hand);
}
