//! `cards/sorceries/promo_w3/brainspoil.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "dd464a76-5f96-4e21-b7c6-4a476e7f9ce6"
fn brainspoil() -> CardIndex {
    card_index("dd464a76-5f96-4e21-b7c6-4a476e7f9ce6")
}

/// `Brainspoil` (`{3}{B}{B}`): destroys target unenchanted creature without
/// allowing regeneration, and excludes enchanted creatures from its targets.
#[test]
fn brainspoil_destroys_unenchanted_creature_ignoring_regeneration() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), swamp(), forest()])
        .battlefield(1, &[index::DRUDGE_SKELETONS, index::GRIZZLY_BEARS, swamp()])
        .hand(0, &[rancor(), brainspoil()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let skeletons = on_battlefield(&engine, p1, index::DRUDGE_SKELETONS).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let p0_forest = on_battlefield(&engine, p0, forest()).unwrap();

    // Enchant P1's Grizzly Bears with Rancor so it is not a legal Brainspoil target.
    tap_mana_where(&mut engine, p0, |id| id == p0_forest);
    cast_with_floating(&mut engine, p0, rancor());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, brainspoil());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected target choice for Brainspoil, got {:?}",
            engine.pending()
        );
    };
    assert!(
        options.contains(&skeletons),
        "unenchanted creature should be a legal target"
    );
    assert!(
        !options.contains(&bears),
        "enchanted creature must not be a legal target"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![skeletons],
                players: vec![],
            },
        )
        .unwrap();

    // Pass to P1 so P1 can put a regeneration shield on Drudge Skeletons in response.
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut engine, p1);
    activate(&mut engine, p1, index::DRUDGE_SKELETONS, 0);
    pass_until(&mut engine, |e| {
        e.state().object(skeletons).unwrap().regeneration_shields == 1
    });

    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_graveyard(&engine, p1, index::DRUDGE_SKELETONS).is_some(),
        "Brainspoil destroys Drudge Skeletons despite its regeneration shield"
    );
    assert!(
        on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_some(),
        "enchanted Grizzly Bears survives"
    );
}

/// `Brainspoil` Transmute (`{1}{B}{B}`, discard): searches library for a card
/// with mana value 5 and puts it into hand, excluding other mana values.
#[test]
fn brainspoil_transmutes_for_mana_value_five_card() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp()])
        .hand(0, &[brainspoil(), index::MIND_S_EYE, index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mind_s_eye = in_hand(&engine, p0, index::MIND_S_EYE).unwrap();
    let bears = in_hand(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    hand_to_library_top(&mut engine, p0, index::GRIZZLY_BEARS);
    hand_to_library_top(&mut engine, p0, index::MIND_S_EYE);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, brainspoil(), 0);
    assert!(
        in_graveyard(&engine, p0, brainspoil()).is_some(),
        "transmuting discards Brainspoil as part of the cost"
    );

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected SearchLibrary prompt, got {:?}", engine.pending());
    };
    assert!(
        options.contains(&mind_s_eye),
        "MV-5 Mind's Eye must be offered by Brainspoil's transmute"
    );
    assert!(
        !options.contains(&bears),
        "MV-2 Grizzly Bears must not be offered"
    );
    assert_eq!(
        options.len(),
        1,
        "only the single MV-5 card should match in a library of Swamps and a 2-drop"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![mind_s_eye],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(mind_s_eye).unwrap().zone, Zone::Hand);
}
