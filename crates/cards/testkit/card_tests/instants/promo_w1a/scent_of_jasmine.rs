//! `cards/sets/1999/src/uds/scent_of_jasmine.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);

// oracle_id = "3a532c2b-a08c-46ab-86f7-c6dee0d6985f"
fn scent_of_jasmine() -> CardIndex {
    card_index("3a532c2b-a08c-46ab-86f7-c6dee0d6985f")
}

/// `Scent of Jasmine` ({W}): offers only white cards in hand (excluding
/// nonwhite spells and colorless Plains) and gains 2 life per revealed card.
#[test]
fn scent_of_jasmine_reveals_only_white_cards_and_gains_life() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            scent_of_jasmine(),
            scent_of_jasmine(),
            index::SAVANNAH_LIONS,
            healing_salve(),
            lightning_bolt(),
            index::PLAINS,
        ],
        &[],
    );
    let lions = in_hand(&engine, P0, index::SAVANNAH_LIONS).unwrap();
    let salve = in_hand(&engine, P0, healing_salve()).unwrap();
    let bolt = in_hand(&engine, P0, lightning_bolt()).unwrap();
    let land = in_hand(&engine, P0, index::PLAINS).unwrap();

    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut engine, P0, scent_of_jasmine());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected reveal prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    assert_eq!(min, 0);
    assert!(options.contains(&lions) && options.contains(&salve));
    assert!(
        !options.contains(&bolt) && !options.contains(&land),
        "only white cards may be revealed: {options:?}"
    );
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![lions, salve],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(
        lk::life(&engine, P0),
        24,
        "2 revealed white cards gain 4 life"
    );
    assert!(
        in_hand(&engine, P0, index::SAVANNAH_LIONS).is_some()
            && in_hand(&engine, P0, healing_salve()).is_some(),
        "revealed cards stay in hand"
    );

    // Revealing 0 white cards is allowed and gains 0 life.
    cast_with_floating(&mut engine, P0, scent_of_jasmine());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut engine);
    assert_eq!(lk::life(&engine, P0), 24);
}
