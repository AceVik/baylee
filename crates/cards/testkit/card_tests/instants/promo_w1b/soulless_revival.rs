//! `cards/instants/promo_w1b/soulless_revival.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn soulless_revival() -> CardIndex {
    card_index("5f00dcc4-38e7-4dde-96d4-f8d4c08b334a")
}

#[test]
fn soulless_revival_returns_own_graveyard_creature_card_only() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[soulless_revival(), grizzly_bears(), forest()],
        &[scathe_zombies()],
    );
    let my_bears = hand_to_graveyard(&mut engine, lk::P0, grizzly_bears());
    let my_forest = hand_to_graveyard(&mut engine, lk::P0, forest());
    let their_zombies = hand_to_graveyard(&mut engine, lk::P1, scathe_zombies());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut engine, lk::P0, soulless_revival());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected graveyard creature target choice");
    };
    assert!(options.contains(&my_bears));
    assert!(!options.contains(&my_forest), "noncreature card excluded");
    assert!(
        !options.contains(&their_zombies),
        "opponent graveyard card excluded"
    );
    lk::aim(&mut engine, &[my_bears], &[]);
    lk::settle(&mut engine);

    assert!(in_hand(&engine, lk::P0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, lk::P0, grizzly_bears()).is_none());
}

#[test]
fn soulless_revival_splices_onto_arcane_and_stays_in_hand() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            index::REACH_THROUGH_MISTS,
            soulless_revival(),
            grizzly_bears(),
        ],
        &[],
    );
    let my_bears = hand_to_graveyard(&mut engine, lk::P0, grizzly_bears());
    let revival = in_hand(&engine, lk::P0, soulless_revival()).unwrap();

    lk::float(
        &mut engine,
        lk::P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 1),
            (ManaColor::Black, 1),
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
    assert!(options.contains(&revival));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![revival],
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
    lk::aim(&mut engine, &[my_bears], &[]);
    lk::settle(&mut engine);

    assert!(in_hand(&engine, lk::P0, soulless_revival()).is_some());
    assert!(in_graveyard(&engine, lk::P0, index::REACH_THROUGH_MISTS).is_some());
    assert!(in_hand(&engine, lk::P0, grizzly_bears()).is_some());
}
