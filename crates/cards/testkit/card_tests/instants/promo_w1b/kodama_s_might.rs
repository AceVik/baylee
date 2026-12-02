//! `cards/instants/promo_w1b/kodama_s_might.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn kodama_s_might() -> CardIndex {
    card_index("c027a8ef-6cdd-4c14-9d4f-b21c63312874")
}

#[test]
fn kodama_s_might_gives_plus_two_plus_two_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[],
        &[kodama_s_might()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut engine, lk::P0, kodama_s_might(), &[bears], &[]);
    assert_eq!(pt(&engine, bears), (4, 4));

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert_eq!(pt(&engine, bears), (2, 2));
}

#[test]
fn kodama_s_might_splices_onto_arcane_and_stays_in_hand() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[],
        &[index::REACH_THROUGH_MISTS, kodama_s_might()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let might = in_hand(&engine, lk::P0, kodama_s_might()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 1), (ManaColor::Green, 1)]);
    cast_with_floating(&mut engine, lk::P0, index::REACH_THROUGH_MISTS);
    let Pending::ChooseCards {
        prompt: ChoicePrompt::Splice,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Splice prompt");
    };
    assert!(options.contains(&might));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![might],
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
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert!(in_hand(&engine, lk::P0, kodama_s_might()).is_some());
    assert!(in_graveyard(&engine, lk::P0, index::REACH_THROUGH_MISTS).is_some());
    assert_eq!(pt(&engine, bears), (4, 4));
}
