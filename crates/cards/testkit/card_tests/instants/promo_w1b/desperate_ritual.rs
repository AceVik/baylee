//! `cards/instants/promo_w1b/desperate_ritual.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn desperate_ritual() -> CardIndex {
    card_index("3620ab8f-b693-4225-bb96-5ca3cb3fa465")
}

#[test]
fn desperate_ritual_adds_three_red_mana() {
    let mut engine = lk::game(SEED, &[], &[], &[desperate_ritual()], &[]);

    lk::float(
        &mut engine,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Red, 1)],
    );
    cast_with_floating(&mut engine, lk::P0, desperate_ritual());
    lk::settle(&mut engine);

    assert_eq!(lk::pool_of(&engine, lk::P0, ManaColor::Red), 3);
    assert_eq!(lk::pool_total(&engine, lk::P0), 3);
}

#[test]
fn desperate_ritual_splices_onto_arcane_and_stays_in_hand() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[index::REACH_THROUGH_MISTS, desperate_ritual()],
        &[],
    );
    let ritual = in_hand(&engine, lk::P0, desperate_ritual()).unwrap();
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len();

    lk::float(
        &mut engine,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Red, 2)],
    );
    cast_with_floating(&mut engine, lk::P0, index::REACH_THROUGH_MISTS);
    let Pending::ChooseCards {
        prompt: ChoicePrompt::Splice,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Splice prompt");
    };
    assert!(options.contains(&ritual));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![ritual],
            },
        )
        .unwrap();
    if matches!(
        engine.pending(),
        Pending::ChooseCards {
            prompt: ChoicePrompt::Splice,
            ..
        }
    ) {
        engine
            .apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
    }
    lk::settle(&mut engine);

    assert!(in_hand(&engine, lk::P0, desperate_ritual()).is_some());
    assert!(in_graveyard(&engine, lk::P0, index::REACH_THROUGH_MISTS).is_some());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        hand_before
    );
    assert_eq!(lk::pool_of(&engine, lk::P0, ManaColor::Red), 3);
}
