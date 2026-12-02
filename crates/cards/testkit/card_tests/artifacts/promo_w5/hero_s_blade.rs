//! `cards/artifacts/.../hero_s_blade.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hero_s_blade() -> CardIndex {
    card_index("e6bcd25d-39b6-4619-8a27-9f3d87f4a17b")
}

fn isamaru_hound_of_konda() -> CardIndex {
    card_index("cfb756dd-6fe1-430a-8f04-8b10cac62a86")
}

/// Gives `+3/+2`, may auto-attach when a legendary creature you control enters
/// (ignoring nonlegendary creatures and opponents' legends), and Equips for `{4}`.
#[test]
fn hero_s_blade_attaches_to_your_entering_legend_and_ignores_others() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                hero_s_blade(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[plains()])
        .hand(0, &[gray_ogre(), isamaru_hound_of_konda()])
        .hand(1, &[isamaru_hound_of_konda()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let blade = on_battlefield(&engine, p0, hero_s_blade()).expect("Blade on board");

    // 1. Nonlegendary Gray Ogre entering does NOT trigger Hero's Blade.
    let two_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| two_lands.contains(&id));
    cast_with_floating(&mut engine, p0, gray_ogre());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(blade).unwrap().attached_to, None);
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");

    // 2. Legendary Isamaru enters -> trigger asks YesNo, attaching for +3/+2 (5/4).
    let one_land: Vec<ObjectId> = lands_of(&engine, p0)
        .into_iter()
        .filter(|&id| !is_tapped(&engine, id))
        .take(1)
        .collect();
    tap_mana_where(&mut engine, p0, |id| one_land.contains(&id));
    cast_with_floating(&mut engine, p0, isamaru_hound_of_konda());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let isamaru = on_battlefield(&engine, p0, isamaru_hound_of_konda()).expect("Isamaru on board");
    assert_eq!(
        engine.state().object(blade).unwrap().attached_to,
        Some(isamaru)
    );
    assert_eq!(pt(&engine, isamaru), (5, 4));

    // 3. Opponent's Isamaru does NOT trigger your Blade.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, isamaru_hound_of_konda());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(blade).unwrap().attached_to,
        Some(isamaru)
    );

    // 4. Back on p0 turn: Equip {4} moves Hero's Blade onto Gray Ogre -> 5/4.
    assert!(walk_to_own_main(&mut engine, p0));
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, hero_s_blade(), 0);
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
        engine.state().object(blade).unwrap().attached_to,
        Some(ogre)
    );
    assert_eq!(pt(&engine, ogre), (5, 4));
    assert_eq!(pt(&engine, isamaru), (2, 2));
}
