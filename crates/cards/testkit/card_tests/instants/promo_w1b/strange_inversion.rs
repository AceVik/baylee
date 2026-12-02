//! `cards/instants/promo_w1b/strange_inversion.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn strange_inversion() -> CardIndex {
    card_index("540f8779-cf29-4582-8b7f-95ebcae92925")
}

#[test]
fn strange_inversion_switches_power_and_toughness_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[index::HORNED_TURTLE],
        &[wall_of_stone()],
        &[strange_inversion(), strange_inversion()],
        &[],
    );
    let turtle = lk::obj(&engine, lk::P0, index::HORNED_TURTLE);
    let wall = lk::obj(&engine, lk::P1, wall_of_stone());

    // 1/4 Horned Turtle becomes 4/1 until EOT.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut engine, lk::P0, strange_inversion(), &[turtle], &[]);
    assert_eq!(pt(&engine, turtle), (4, 1));

    // 0/8 Wall of Stone becomes 8/0 and dies to zero toughness.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut engine, lk::P0, strange_inversion(), &[wall], &[]);
    assert!(in_graveyard(&engine, lk::P1, wall_of_stone()).is_some());

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert_eq!(pt(&engine, turtle), (1, 4));
}

#[test]
fn strange_inversion_splices_onto_arcane_and_stays_in_hand() {
    let mut engine = lk::game(
        SEED,
        &[index::HORNED_TURTLE],
        &[],
        &[index::REACH_THROUGH_MISTS, strange_inversion()],
        &[],
    );
    let turtle = lk::obj(&engine, lk::P0, index::HORNED_TURTLE);
    let inv = in_hand(&engine, lk::P0, strange_inversion()).unwrap();

    lk::float(
        &mut engine,
        lk::P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 1),
            (ManaColor::Red, 1),
        ],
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
    assert!(options.contains(&inv));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![inv],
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
    lk::aim(&mut engine, &[turtle], &[]);
    lk::settle(&mut engine);

    assert!(in_hand(&engine, lk::P0, strange_inversion()).is_some());
    assert!(in_graveyard(&engine, lk::P0, index::REACH_THROUGH_MISTS).is_some());
    assert_eq!(pt(&engine, turtle), (4, 1));
}
