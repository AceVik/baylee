//! `cards/artifacts/.../inventor_s_goggles.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn inventor_s_goggles() -> CardIndex {
    card_index("ee32ab1a-1120-4c34-a538-7bde9eff5a6e")
}

fn restoration_specialist() -> CardIndex {
    card_index("36f71d49-0f64-4b5d-b1ee-bb0af5e9db9a")
}

/// Grants `+1/+2`, may auto-attach whenever an Artificer you control enters
/// (ignoring non-Artificers and opponent Artificers), and Equips for `{2}`.
#[test]
fn inventor_s_goggles_attaches_to_your_entering_artificer_and_equips() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[inventor_s_goggles(), plains(), plains(), plains(), plains()],
        )
        .battlefield(1, &[plains(), plains()])
        .hand(0, &[gray_ogre(), restoration_specialist()])
        .hand(1, &[restoration_specialist()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let goggles = on_battlefield(&engine, p0, inventor_s_goggles()).expect("Goggles on board");

    // 1. Non-Artificer Gray Ogre entering does NOT trigger Inventor's Goggles.
    let two_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| two_lands.contains(&id));
    cast_with_floating(&mut engine, p0, gray_ogre());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(goggles).unwrap().attached_to, None);
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");

    // 2. Artificer Restoration Specialist enters -> YesNo(true) attaches (+1/+2 -> 3/3).
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, restoration_specialist());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let specialist = on_battlefield(&engine, p0, restoration_specialist())
        .expect("Restoration Specialist on board");
    assert_eq!(
        engine.state().object(goggles).unwrap().attached_to,
        Some(specialist)
    );
    assert_eq!(pt(&engine, specialist), (3, 3));

    // 3. Opponent's Artificer does NOT trigger p0's Goggles.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, restoration_specialist());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(goggles).unwrap().attached_to,
        Some(specialist)
    );

    // 4. Back on p0 turn: Equip {2} moves Goggles onto Gray Ogre -> 3/4.
    assert!(walk_to_own_main(&mut engine, p0));
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, inventor_s_goggles(), 0);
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

    assert_eq!(
        engine.state().object(goggles).unwrap().attached_to,
        Some(ogre)
    );
    assert_eq!(pt(&engine, ogre), (3, 4));
    assert_eq!(pt(&engine, specialist), (2, 1));
}
