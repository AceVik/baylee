//! `cards/artifacts/.../conjurer_s_closet.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn conjurer_s_closet() -> CardIndex {
    card_index("cd1eda60-53e4-44d0-9b2c-7a57395e291f")
}

fn act_of_treason() -> CardIndex {
    card_index("9d08af23-9f4a-4097-9abc-3b17475ab744")
}

/// At end step, blinking an opponent's borrowed creature returns it
/// permanently under your control as a new object; declining leaves it intact.
#[test]
fn conjurer_s_closet_blinks_creature_permanently_under_your_control() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[conjurer_s_closet(), mountain(), mountain(), mountain()],
        )
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[act_of_treason()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("p1 Gray Ogre on board");
    let ogre_identity = identity(&engine, ogre);

    // Borrow opponent's Gray Ogre until end of turn.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, act_of_treason());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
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
    assert_eq!(engine.state().object(ogre).unwrap().controller, p0);

    // Advance to end step where Conjurer's Closet triggers.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Returned as a fresh object permanently controlled by p0 even on p1's turn.
    let new_ogre = on_battlefield(&engine, p0, gray_ogre()).expect("blinked Gray Ogre under p0");
    assert_ne!(identity(&engine, new_ogre), ogre_identity);

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(engine.state().object(new_ogre).unwrap().controller, p0);
}

/// Declining the optional blink leaves the targeted creature undisturbed.
#[test]
fn conjurer_s_closet_may_be_declined() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[conjurer_s_closet(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).expect("Elves on board");
    let before = identity(&engine, elves);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    reach_their_main_phase(&mut engine, p1);

    let after = on_battlefield(&engine, p0, llanowar_elves()).expect("Elves still on board");
    assert_eq!(identity(&engine, after), before);
}
