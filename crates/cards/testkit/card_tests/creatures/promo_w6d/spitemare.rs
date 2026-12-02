//! Behavioral tests for Spitemare.

#[allow(clippy::wildcard_imports)]
use super::*;

fn spitemare() -> CardIndex {
    card_index("cf4d8b19-fd11-4200-9871-896772019f4c")
}

#[test]
fn spitemare_reflects_combat_and_spell_damage_to_any_target() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[spitemare(), mountain()])
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mare = on_battlefield(&engine, p0, spitemare()).expect("spitemare on board");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre on board");

    // Combat damage (2 from Gray Ogre) triggers 2 damage to opponent.
    let _ = attack_and_collect_blocks(&mut engine, mare, p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(ogre, mare)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, 18);

    // Lethal 3 damage from Lightning Bolt still reflects 3 damage to p1.
    cast_from_hand(&mut engine, p0, lightning_bolt());
    aim_at(&mut engine, p0, mare);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, spitemare()).is_some());
    assert_eq!(engine.state().players[1].life, 15);
}
