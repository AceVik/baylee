//! `cards/artifacts/.../heart_piercer_bow.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn heart_piercer_bow() -> CardIndex {
    card_index("ebe9dad7-d74d-4fa8-b17a-88ff79209379")
}

/// Whenever equipped creature attacks, Heart-Piercer Bow deals 1 damage to
/// target creature defending player controls before blockers are declared.
#[test]
fn heart_piercer_bow_pings_defenders_creature_when_equipped_attacker_swings() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[heart_piercer_bow(), gray_ogre(), hill_giant(), plains()],
        )
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let giant = on_battlefield(&engine, p0, hill_giant()).expect("Hill Giant on board");
    let opp_elves = on_battlefield(&engine, p1, llanowar_elves()).expect("p1 Elves on board");

    // Equip {1} onto Gray Ogre.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, heart_piercer_bow(), 0);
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

    // First combat with unequipped Hill Giant: Bow trigger does not fire.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(giant, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert_eq!(
        engine.state().object(opp_elves).unwrap().zone,
        Zone::Battlefield
    );
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);
    assert!(walk_to_own_main(&mut engine, p0));

    // Now attack with equipped Gray Ogre: trigger targets and kills Llanowar Elves.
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
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected Bow attack target prompt, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&opp_elves));
    assert!(!options.contains(&giant));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert_eq!(
        engine.state().object(opp_elves).unwrap().zone,
        Zone::Graveyard
    );
}
