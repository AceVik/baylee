//! `cards/instants/promo_w1b/dampen_thought.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn dampen_thought() -> CardIndex {
    card_index("fa0ef984-b4e0-4c48-978c-0648e49d53f5")
}

#[test]
fn dampen_thought_mills_four_cards_from_target_player() {
    let mut engine = lk::game(SEED, &[], &[], &[dampen_thought()], &[]);
    let lib_before = kit::library_of(&engine, lk::P1).len();
    assert_eq!(kit::graveyard_of(&engine, lk::P1).len(), 0);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, dampen_thought());
    engine
        .apply(lk::P0, PlayerAction::ChoosePlayer(lk::P1))
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(kit::library_of(&engine, lk::P1).len(), lib_before - 4);
    assert_eq!(kit::graveyard_of(&engine, lk::P1).len(), 4);
}

#[test]
fn dampen_thought_splices_onto_arcane_and_stays_in_hand() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[index::REACH_THROUGH_MISTS, dampen_thought()],
        &[],
    );
    let dampen = in_hand(&engine, lk::P0, dampen_thought()).unwrap();
    let lib_before = kit::library_of(&engine, lk::P1).len();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, lk::P0, index::REACH_THROUGH_MISTS);
    let Pending::ChooseCards {
        prompt: ChoicePrompt::Splice,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Splice prompt");
    };
    assert!(options.contains(&dampen));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![dampen],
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
    engine
        .apply(lk::P0, PlayerAction::ChoosePlayer(lk::P1))
        .unwrap();
    lk::settle(&mut engine);

    assert!(in_hand(&engine, lk::P0, dampen_thought()).is_some());
    assert!(in_graveyard(&engine, lk::P0, index::REACH_THROUGH_MISTS).is_some());
    assert_eq!(kit::library_of(&engine, lk::P1).len(), lib_before - 4);
    assert_eq!(kit::graveyard_of(&engine, lk::P1).len(), 4);
}
