//! `cards/artifacts/.../slab_hammer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn slab_hammer() -> CardIndex {
    card_index("f353948c-b5f9-4840-a89a-19206dde9d47")
}

/// Whenever equipped creature attacks, you may return a land you control to
/// its owner's hand to give that creature `+2/+2` until end of turn; declining
/// leaves the land and gives no bonus.
#[test]
fn slab_hammer_may_bounce_your_land_on_attack_for_plus_two_plus_two() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[slab_hammer(), gray_ogre(), plains(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");

    // Equip {2}.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, slab_hammer(), 0);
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

    // Attack 1: decline returning a land -> no pump, deals 2 damage.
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
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert_eq!(pt(&engine, ogre), (2, 2));
    assert_eq!(lands_of(&engine, p0).len(), 2);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(engine.state().players[1].life, 18);

    // Attack 2: bounce one Plains -> creature becomes 4/4 until EOT and deals 4 damage.
    assert!(walk_to_own_main(&mut engine, p0));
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
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected land return choice");
    };
    let returned = options[0];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![returned],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert_eq!(engine.state().object(returned).unwrap().zone, Zone::Hand);
    assert_eq!(lands_of(&engine, p0).len(), 1);
    assert_eq!(pt(&engine, ogre), (4, 4));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(engine.state().players[1].life, 14);
    assert_eq!(pt(&engine, ogre), (2, 2));
}
