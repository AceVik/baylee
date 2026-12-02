//! `cards/instants/promo_w1b/hideous_laughter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn hideous_laughter() -> CardIndex {
    card_index("e9022d1c-2f5c-4a1f-a44e-0e4f9651e729")
}

#[test]
fn hideous_laughter_shrinks_all_creatures_by_two_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears(), index::HILL_GIANT],
        &[scathe_zombies(), index::CRAW_WURM],
        &[hideous_laughter()],
        &[],
    );
    let giant = lk::obj(&engine, lk::P0, index::HILL_GIANT);
    let wurm = lk::obj(&engine, lk::P1, index::CRAW_WURM);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut engine, lk::P0, hideous_laughter());
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, lk::P0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, lk::P1, scathe_zombies()).is_some());
    assert_eq!(pt(&engine, giant), (1, 1));
    assert_eq!(pt(&engine, wurm), (4, 2));

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert_eq!(pt(&engine, giant), (3, 3));
    assert_eq!(pt(&engine, wurm), (6, 4));
}

#[test]
fn hideous_laughter_splices_onto_arcane_and_stays_in_hand() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[scathe_zombies()],
        &[index::REACH_THROUGH_MISTS, hideous_laughter()],
        &[],
    );
    let laughter = in_hand(&engine, lk::P0, hideous_laughter()).unwrap();

    lk::float(
        &mut engine,
        lk::P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 3),
            (ManaColor::Black, 2),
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
    assert!(options.contains(&laughter));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![laughter],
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

    assert!(in_hand(&engine, lk::P0, hideous_laughter()).is_some());
    assert!(in_graveyard(&engine, lk::P0, index::REACH_THROUGH_MISTS).is_some());
    assert!(in_graveyard(&engine, lk::P0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, lk::P1, scathe_zombies()).is_some());
}
