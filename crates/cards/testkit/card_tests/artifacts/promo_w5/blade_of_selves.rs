//! `cards/artifacts/.../blade_of_selves.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn blade_of_selves() -> CardIndex {
    card_index("9c329f3d-4d0a-4012-8aa6-92afdd120a52")
}

/// Equip `{4}` grants myriad: in a three-player game, attacking one opponent
/// creates a tapped token copy attacking the other opponent and exiles it at
/// end of combat.
#[test]
fn blade_of_selves_myriad_creates_attacking_copy_for_third_seat_and_exiles() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let p2 = PlayerId::new(2);
    let mut engine = Duel::table(SEED, plains(), 3)
        .battlefield(
            0,
            &[
                blade_of_selves(),
                gray_ogre(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, blade_of_selves(), 0);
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

    assert!(keywords(&engine, ogre).contains(KeywordSet::MYRIAD));

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(ogre, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert_eq!(tokens_of(&engine, p0).len(), 1);
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert_eq!(engine.state().players[1].life, 18);
    assert_eq!(engine.state().players[2].life, 18);
    assert!(tokens_of(&engine, p0).is_empty());
}
