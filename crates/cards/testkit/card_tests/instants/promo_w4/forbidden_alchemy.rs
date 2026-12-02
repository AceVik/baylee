//! `cards/instants/mv_3/forbidden_alchemy.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);

// oracle_id = "66d65cda-e3d1-4a00-8ff3-c6d5ef0ab0c1"
fn forbidden_alchemy() -> CardIndex {
    card_index("66d65cda-e3d1-4a00-8ff3-c6d5ef0ab0c1")
}

/// Forbidden Alchemy (`{2}{U}`, Flashback `{6}{B}`): looks at the top four
/// cards of your library, puts one into your hand and the rest into your
/// graveyard; repeats via Flashback and exiles itself.
#[test]
fn forbidden_alchemy_puts_one_in_hand_three_in_gy_and_flashes_back() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            forbidden_alchemy(),
            index::SHOCK,
            index::LIGHTNING_BOLT,
            index::GRIZZLY_BEARS,
            index::SOL_RING,
        ],
        &[],
    );
    let shock_id = hand_to_library_top(&mut engine, P0, index::SHOCK);
    let bolt_id = hand_to_library_top(&mut engine, P0, index::LIGHTNING_BOLT);
    let bears_id = hand_to_library_top(&mut engine, P0, index::GRIZZLY_BEARS);
    let ring_id = hand_to_library_top(&mut engine, P0, index::SOL_RING);
    let lib_before = library_size(&engine, P0);

    // Cast from hand ({2}{U}): pick Sol Ring; other 3 go to graveyard.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, P0, forbidden_alchemy());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected look-at-4 choice, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 4);
    assert!(options.contains(&ring_id));
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![ring_id],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, ring_id), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, shock_id), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, bolt_id), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, bears_id), Zone::Graveyard);
    assert_eq!(library_size(&engine, P0), lib_before - 4);

    // Cast via Flashback ({6}{B}): picks 1 of next 4, puts 3 in GY, exiles itself.
    let gy_card = in_graveyard(&engine, P0, forbidden_alchemy()).expect("in graveyard");
    lk::float(&mut engine, P0, &[(ManaColor::Black, 7)]);
    engine
        .apply(P0, PlayerAction::CastSpell { card: gy_card })
        .expect("cast via Flashback");
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let fb = options
            .iter()
            .find(|o| o.kind == CastModeKind::Flashback)
            .expect("Flashback offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(fb.index).unwrap()),
            )
            .unwrap();
    }
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!(
            "expected second look-at-4 choice, got {:?}",
            engine.pending()
        );
    };
    let pick = options[0];
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![pick],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, pick), Zone::Hand);
    assert_eq!(library_size(&engine, P0), lib_before - 8);
    assert_eq!(lk::zone_of(&engine, gy_card), Zone::Exile);
}
