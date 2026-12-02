//! `cards/artifacts/.../skyblinder_staff.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn skyblinder_staff() -> CardIndex {
    card_index("3fea3d1a-067b-4eae-8433-f7e1e7b724a3")
}

/// Equipped creature gets `+1/+0` and cannot be blocked by creatures with
/// flying, while grounded defenders can still block it.
#[test]
fn skyblinder_staff_pumps_and_prevents_blocking_by_flyers() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                skyblinder_staff(),
                gray_ogre(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[air_elemental(), hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let flyer = on_battlefield(&engine, p1, air_elemental()).expect("Air Elemental on board");
    let grounded = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, skyblinder_staff(), 0);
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

    assert_eq!(pt(&engine, ogre), (3, 2));

    let blocks = attack_and_collect_blocks(&mut engine, ogre, p1);
    let can_block = |id: ObjectId| {
        blocks
            .iter()
            .any(|opt| opt.blocker == id && opt.attackers.contains(&ogre))
    };
    assert!(!can_block(flyer), "flying Air Elemental cannot block");
    assert!(can_block(grounded), "non-flying Hill Giant can block");
}
