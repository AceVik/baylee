//! `cards/instants/promo_w1b/lifted_by_clouds.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn lifted_by_clouds() -> CardIndex {
    card_index("ef742509-4474-42d0-8bca-71ec2be3d4f1")
}

#[test]
fn lifted_by_clouds_grants_flying_until_eot_preventing_ground_blocks() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[grizzly_bears()],
        &[lifted_by_clouds()],
        &[],
    );
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let their_bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 3)]);
    lk::cast_at(&mut engine, lk::P0, lifted_by_clouds(), &[my_bears], &[]);
    assert!(keywords(&engine, my_bears).contains(KeywordSet::FLYING));

    let offer = lk::attack(&mut engine, &[my_bears]);
    assert!(
        !lk::may_block(&offer, their_bears, my_bears),
        "ground creature cannot block flying attacker"
    );
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert!(!keywords(&engine, my_bears).contains(KeywordSet::FLYING));
}

#[test]
fn lifted_by_clouds_splices_onto_arcane_and_stays_in_hand() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[],
        &[index::REACH_THROUGH_MISTS, lifted_by_clouds()],
        &[],
    );
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let lifted = in_hand(&engine, lk::P0, lifted_by_clouds()).unwrap();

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
    assert!(options.contains(&lifted));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![lifted],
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

    assert!(in_hand(&engine, lk::P0, lifted_by_clouds()).is_some());
    assert!(in_graveyard(&engine, lk::P0, index::REACH_THROUGH_MISTS).is_some());
    assert!(keywords(&engine, my_bears).contains(KeywordSet::FLYING));
}
