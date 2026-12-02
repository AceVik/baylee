//! `cards/artifacts/.../throwing_knife.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn throwing_knife() -> CardIndex {
    card_index("c3973121-ed59-48b3-8efa-754a1b2c704d")
}

/// Gives `+2/+0`, and on attack lets you sacrifice Throwing Knife to deal 2
/// damage to any target (or decline and keep it attached).
#[test]
fn throwing_knife_declines_then_sacrifices_for_two_damage_on_attack() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[throwing_knife(), gray_ogre(), plains(), plains()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let knife = on_battlefield(&engine, p0, throwing_knife()).expect("Knife on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("p0 Ogre on board");
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).expect("p1 Ogre on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, throwing_knife(), 0);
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

    assert_eq!(pt(&engine, ogre), (4, 2));

    // Attack 1: decline sacrificing Throwing Knife -> no 2 damage, Knife stays equipped.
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
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_ogre],
                players: vec![],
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

    assert_eq!(
        engine.state().object(knife).unwrap().zone,
        Zone::Battlefield
    );
    assert_eq!(
        engine.state().object(opp_ogre).unwrap().zone,
        Zone::Battlefield
    );
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(engine.state().players[1].life, 16);

    // Attack 2: sacrifice Throwing Knife -> kills p1's 2/2 Gray Ogre before blockers.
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
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![knife],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert_eq!(engine.state().object(knife).unwrap().zone, Zone::Graveyard);
    assert_eq!(
        engine.state().object(opp_ogre).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(pt(&engine, ogre), (2, 2));
}
