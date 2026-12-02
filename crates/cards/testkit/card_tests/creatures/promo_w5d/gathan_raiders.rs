#[allow(clippy::wildcard_imports)]
use super::*;

fn gathan_raiders() -> CardIndex {
    card_index("31ea0a21-9c47-4917-9df9-3469b6e5243d")
}

#[test]
fn gathan_raiders_morphs_by_discarding_and_gets_hellbent_bonus() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .hand(0, &[gathan_raiders(), mountain(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, gathan_raiders());
    let slot = choose_cast_kind(&engine, CastModeKind::Disguise);
    engine.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let raiders = on_battlefield(&engine, p0, gathan_raiders()).expect("face-down Raiders out");
    assert!(
        engine
            .state()
            .object(raiders)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&engine, raiders), (2, 2));

    let discard = in_hand(&engine, p0, mountain()).expect("Mountain in hand");
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: raiders,
                ability_index: baylee_engine::choice::TURN_FACE_UP,
            },
        )
        .unwrap();
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected Morph discard ChooseCards");
    };
    assert!(options.contains(&discard));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discard],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        !engine
            .state()
            .object(raiders)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(hand_size(&engine, p0), 1);
    assert_eq!(pt(&engine, raiders), (3, 3));

    hand_to_graveyard(&mut engine, p0, plains());
    assert_eq!(hand_size(&engine, p0), 0);
    assert_eq!(pt(&engine, raiders), (5, 5));
}
