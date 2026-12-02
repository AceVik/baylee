//! Fell Flagship behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fell_flagship() -> CardIndex {
    card_index("e5afa88a-8bde-47fe-a890-3759f807360f")
}

fn fathom_fleet_firebrand() -> CardIndex {
    card_index("a297f9a2-3461-4138-8a3e-75027cbdbe12")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn fell_flagship_pumps_pirates_and_makes_damaged_player_discard() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[fell_flagship(), fathom_fleet_firebrand(), benalish_hero()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let flagship = on_battlefield(&engine, p0, fell_flagship()).expect("Flagship on board");
    let pirate = on_battlefield(&engine, p0, fathom_fleet_firebrand()).expect("Pirate on board");
    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");

    assert_eq!(pt(&engine, pirate), (3, 2), "Pirate gets +1/+0");
    assert_eq!(pt(&engine, hero), (1, 1), "non-Pirate unaffected");

    // Buffed Pirate has power 3, enough to Crew 3 by itself.
    activate(&mut engine, p0, fell_flagship(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![pirate],
            },
        )
        .expect("crew Fell Flagship");
    pass_until(&mut engine, stack_is_empty);

    assert!(types(&engine, flagship).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, flagship), (3, 3));

    let p1_hand_before = engine.state().zones.list(ZoneLocation::Hand(p1)).len();
    let _ = attack_and_collect_blocks(&mut engine, flagship, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .expect("no blockers");
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p1)
            || stack_is_empty(e)
    });
    if let Pending::ChooseCards { options, .. } = engine.pending().clone() {
        engine
            .apply(
                p1,
                PlayerAction::ChooseObjects {
                    objects: vec![options[0]],
                },
            )
            .expect("damaged player discards a card");
    }
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[1].life, 17);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)).len(),
        p1_hand_before - 1
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        1
    );
}
