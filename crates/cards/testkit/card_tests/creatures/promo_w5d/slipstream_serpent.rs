#[allow(clippy::wildcard_imports)]
use super::*;

fn slipstream_serpent() -> CardIndex {
    card_index("aa1152cb-255f-43fa-81f5-430304ce4d98")
}

#[test]
fn slipstream_serpent_requires_islands_and_supports_morph() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[slipstream_serpent(), island()])
        .battlefield(1, &[plains(), swamp(), plains()])
        .hand(1, &[vindicate(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let serpent = on_battlefield(&engine, p0, slipstream_serpent()).expect("Serpent out");
    let my_island = on_battlefield(&engine, p0, island()).expect("P0 Island out");
    assert_eq!(pt(&engine, serpent), (6, 6));

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let Pending::ChooseAttackers { attackers, .. } = engine.pending().clone() else {
        panic!("expected ChooseAttackers");
    };
    assert!(!attackers.contains(&serpent));
    engine
        .apply(p0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();

    reach_their_main_phase(&mut engine, p1);
    let their_island = in_hand(&engine, p1, island()).expect("P1 Island in hand");
    engine
        .apply(p1, PlayerAction::PlayLand { card: their_island })
        .unwrap();

    reach_their_main_phase(&mut engine, p0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let Pending::ChooseAttackers { attackers, .. } = engine.pending().clone() else {
        panic!("expected P0 Turn 3 ChooseAttackers");
    };
    assert!(attackers.contains(&serpent));
    engine
        .apply(p0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, vindicate());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![my_island],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, slipstream_serpent()).is_some());
}

#[test]
fn slipstream_serpent_morphs_and_turns_face_up() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(); 9])
        .hand(0, &[slipstream_serpent()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, slipstream_serpent());
    let slot = choose_cast_kind(&engine, CastModeKind::Disguise);
    engine.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let serpent = on_battlefield(&engine, p0, slipstream_serpent()).expect("Serpent face down");
    assert_eq!(pt(&engine, serpent), (2, 2));

    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: serpent,
                ability_index: baylee_engine::choice::TURN_FACE_UP,
            },
        )
        .unwrap();
    assert_eq!(pt(&engine, serpent), (6, 6));
}
