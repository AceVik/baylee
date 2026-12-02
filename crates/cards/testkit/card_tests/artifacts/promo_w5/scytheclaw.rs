//! `cards/artifacts/.../scytheclaw.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn scytheclaw() -> CardIndex {
    card_index("a75ddd9c-2574-46e9-ac85-58082789ff3e")
}

/// Living weapon attaches to a 1/1 Germ, and when the equipped creature deals
/// combat damage to a player they lose half their life rounded up.
#[test]
fn scytheclaw_living_weapon_buffs_and_halves_damaged_players_life_rounded_up() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), plains(), plains()])
        .hand(0, &[scytheclaw()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, scytheclaw());
    pass_until(&mut engine, stack_is_empty);

    let claw = on_battlefield(&engine, p0, scytheclaw()).expect("Scytheclaw on board");
    let germ = tokens_of(&engine, p0)[0];
    assert_eq!(engine.state().object(claw).unwrap().attached_to, Some(germ));
    assert_eq!(pt(&engine, germ), (1, 1));

    // Next p0 turn: 1 combat damage drops p1 20 -> 19, then Scytheclaw halves 19 rounded up (10) -> 9.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));

    let _ = attack_and_collect_blocks(&mut engine, germ, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert_eq!(engine.state().players[1].life, 9);
}

/// Equip `{3}` moves Scytheclaw onto another creature (letting the 0/0 Germ die).
#[test]
fn scytheclaw_equips_for_three_and_triggers_on_new_bearer() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[scytheclaw(), gray_ogre(), plains(), plains(), plains()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let claw = on_battlefield(&engine, p0, scytheclaw()).expect("Scytheclaw on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, scytheclaw(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(claw).unwrap().attached_to, Some(ogre));
    assert_eq!(pt(&engine, ogre), (3, 3));

    // 3 combat damage drops p1 20 -> 17; half of 17 rounded up = 9 -> 8.
    let _ = attack_and_collect_blocks(&mut engine, ogre, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, 8);
}
