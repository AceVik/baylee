//! `cards/instants/promo_w1b/consuming_vortex.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn consuming_vortex() -> CardIndex {
    card_index("863bb8d8-4571-4775-87e3-d6f3ec88c835")
}

#[test]
fn consuming_vortex_bounces_target_creature_only() {
    let mut engine = lk::game(
        SEED,
        &[sol_ring(), island()],
        &[grizzly_bears()],
        &[consuming_vortex()],
        &[],
    );
    let ring = lk::obj(&engine, lk::P0, sol_ring());
    let my_island = lk::obj(&engine, lk::P0, island());
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, consuming_vortex());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice");
    };
    assert!(options.contains(&bears));
    assert!(!options.contains(&ring) && !options.contains(&my_island));
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert!(in_hand(&engine, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_none());
}

#[test]
fn consuming_vortex_splices_onto_arcane_and_stays_in_hand() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[index::REACH_THROUGH_MISTS, consuming_vortex()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let vortex = in_hand(&engine, lk::P0, consuming_vortex()).unwrap();

    // Reach Through Mists {U} + Splice {3}{U} = 5 mana (all Blue pays).
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut engine, lk::P0, index::REACH_THROUGH_MISTS);
    let Pending::ChooseCards {
        prompt: ChoicePrompt::Splice,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Splice prompt");
    };
    assert!(options.contains(&vortex));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![vortex],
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

    assert!(in_hand(&engine, lk::P0, consuming_vortex()).is_some());
    assert!(in_graveyard(&engine, lk::P0, index::REACH_THROUGH_MISTS).is_some());
    assert!(in_hand(&engine, lk::P1, grizzly_bears()).is_some());
}
