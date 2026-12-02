//! `crates/cards/sets/2016/src/kld/saheeli_rai.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("5f3fe679-aff1-41b3-8d75-c78c2c0636f0")
}

#[test]
fn saheeli_rai_scry_copy_and_artifact_tutor() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[gray_ogre()])
        .hand(0, &[card(), sol_ring(), darksteel_gargoyle()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Blue, 1);
    float_mana(&mut engine, p0, ManaColor::Red, 2);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let saheeli = on_battlefield(&engine, p0, card()).expect("Saheeli enters");

    // +1 scries 1 and deals 1 damage to each opponent.
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::Arrange {
                prompt: ArrangePrompt::Scry,
                ..
            }
        )
    });
    let cards = match engine.pending() {
        Pending::Arrange { cards, .. } => cards.clone(),
        other => panic!("expected scry arrange, got {other:?}"),
    };
    engine.apply(p0, look_answer(&cards, &[])).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 19);

    // -2 creates a hasty artifact token copy of Gray Ogre and exiles it at end step.
    cross_into_the_next_own_main(&mut engine, p0);
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[ogre]);
    pass_until(&mut engine, stack_is_empty);
    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&engine, tokens[0]), (2, 2));
    assert!(types(&engine, tokens[0]).contains(TypeSet::ARTIFACT));
    assert!(keywords(&engine, tokens[0]).contains(KeywordSet::HASTE));

    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(tokens_of(&engine, p0).len(), 0);

    // -7 tutors up to three artifact cards with different names onto the battlefield.
    let lib_ring = hand_to_library_top(&mut engine, p0, sol_ring());
    let lib_garg = hand_to_library_top(&mut engine, p0, darksteel_gargoyle());
    add_loyalty(&mut engine, p0, saheeli, 5);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![lib_ring, lib_garg],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, sol_ring()).is_some());
    assert!(on_battlefield(&engine, p0, darksteel_gargoyle()).is_some());
    let _ = p1;
}
