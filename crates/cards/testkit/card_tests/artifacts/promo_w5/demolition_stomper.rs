//! `cards/artifacts/.../demolition_stomper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn demolition_stomper() -> CardIndex {
    card_index("282e5e5f-365a-4e11-aeac-ead71d1cf68a")
}

/// Crew 5 animates Demolition Stomper as a 10/7 artifact creature that cannot
/// be blocked by creatures with power 2 or less.
#[test]
fn demolition_stomper_crews_five_and_cannot_be_blocked_by_small_creatures() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[demolition_stomper(), hill_giant(), gray_ogre()])
        .battlefield(1, &[gray_ogre(), hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let stomper = on_battlefield(&engine, p0, demolition_stomper()).expect("Stomper on board");
    let my_giant = on_battlefield(&engine, p0, hill_giant()).expect("p0 Giant on board");
    let my_ogre = on_battlefield(&engine, p0, gray_ogre()).expect("p0 Ogre on board");
    let their_ogre = on_battlefield(&engine, p1, gray_ogre()).expect("p1 Ogre on board");
    let their_giant = on_battlefield(&engine, p1, hill_giant()).expect("p1 Giant on board");

    activate(&mut engine, p0, demolition_stomper(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![my_giant, my_ogre],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, stomper), (10, 7));

    let blocks = attack_and_collect_blocks(&mut engine, stomper, p1);
    let can_block = |id: ObjectId| {
        blocks
            .iter()
            .any(|opt| opt.blocker == id && opt.attackers.contains(&stomper))
    };
    assert!(!can_block(their_ogre), "power 2 cannot block");
    assert!(can_block(their_giant), "power 3 can block");
}
