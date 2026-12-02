//! `cards/instants/promo_w1b/blessed_breath.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn blessed_breath() -> CardIndex {
    card_index("e83e1f99-1f9b-49fc-bdc7-5f6335e401e4")
}

#[test]
fn blessed_breath_grants_chosen_color_protection_only_to_your_creature_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[grizzly_bears(), gray_ogre()],
        &[blessed_breath(), shock(), shock()],
        &[],
    );
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let their_bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let ogre = lk::obj(&engine, lk::P1, gray_ogre());

    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, lk::P0, blessed_breath());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice");
    };
    assert!(options.contains(&my_bears) && !options.contains(&their_bears));
    lk::aim(&mut engine, &[my_bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    lk::settle(&mut engine);

    // Protection from red prevents red spells from targeting it...
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, lk::P0, shock());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Shock target choice");
    };
    assert!(!options.contains(&my_bears));
    lk::aim(&mut engine, &[their_bears], &[]);
    lk::settle(&mut engine);

    // ...and prevents red creatures from blocking it in combat.
    let offer = lk::attack(&mut engine, &[my_bears]);
    assert!(!lk::may_block(&offer, ogre, my_bears));
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, lk::P1), 18);

    // Protection expires at cleanup.
    kit::walk_to_next_own_main(&mut engine, lk::P0);
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, lk::P0, shock(), &[my_bears], &[]);
    assert!(on_battlefield(&engine, lk::P0, grizzly_bears()).is_none());
}

#[test]
fn blessed_breath_splices_onto_arcane_and_stays_in_hand() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[gray_ogre()],
        &[index::REACH_THROUGH_MISTS, blessed_breath(), shock()],
        &[],
    );
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let bb = in_hand(&engine, lk::P0, blessed_breath()).unwrap();
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len();

    lk::float(
        &mut engine,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::White, 1)],
    );
    cast_with_floating(&mut engine, lk::P0, index::REACH_THROUGH_MISTS);
    let Pending::ChooseCards {
        prompt: ChoicePrompt::Splice,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Splice prompt, got {:?}", engine.pending());
    };
    assert!(options.contains(&bb));
    engine
        .apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![bb] })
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
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    lk::settle(&mut engine);

    assert!(in_hand(&engine, lk::P0, blessed_breath()).is_some());
    assert!(in_graveyard(&engine, lk::P0, index::REACH_THROUGH_MISTS).is_some());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        hand_before
    );

    // Spliced protection from red forbids Shock from targeting my_bears.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, lk::P0, shock());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Shock target choice");
    };
    assert!(!options.contains(&my_bears));
    let ogre = lk::obj(&engine, lk::P1, gray_ogre());
    lk::aim(&mut engine, &[ogre], &[]);
    lk::settle(&mut engine);
}
