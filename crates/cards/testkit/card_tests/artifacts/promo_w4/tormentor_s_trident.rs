//! `cards/artifacts/.../tormentor_s_trident.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn tormentor_s_trident() -> CardIndex {
    card_index("b74992b8-2857-403b-88cf-f2718873571a")
}

/// Equipped creature gets `+3/+0` and must attack each combat if able.
#[test]
fn tormentor_s_trident_grants_plus_three_power_and_must_attack() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                tormentor_s_trident(),
                gray_ogre(),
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
    activate(&mut engine, p0, tormentor_s_trident(), 0);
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

    assert_eq!(pt(&engine, ogre), (5, 2));

    // At combat, declining to attack with equipped Gray Ogre must be refused.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    assert!(
        engine
            .apply(p0, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err()
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(ogre, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(engine.state().players[1].life, 15);
}
