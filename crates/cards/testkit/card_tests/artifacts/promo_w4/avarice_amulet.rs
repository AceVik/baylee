//! `cards/artifacts/.../avarice_amulet.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn avarice_amulet() -> CardIndex {
    card_index("4c71074b-b8bf-47f4-87e4-67c275abdbc5")
}

/// Equipped creature gets `+2/+0`, vigilance, and upkeep draw; when it dies,
/// target opponent gains control of Avarice Amulet and can equip it too.
#[test]
fn avarice_amulet_buffs_draws_on_upkeep_and_transfers_on_equipped_death() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                avarice_amulet(),
                gray_ogre(),
                mountain(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[hill_giant(), plains(), plains()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let amulet = on_battlefield(&engine, p0, avarice_amulet()).expect("Avarice Amulet on board");

    // Equip {2}.
    tap_all_mana_but(&mut engine, p0, Some(mountain()));
    activate(&mut engine, p0, avarice_amulet(), 0);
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
    assert!(keywords(&engine, ogre).contains(KeywordSet::VIGILANCE));

    // Attack with vigilance: Gray Ogre stays untapped and deals 4 damage.
    let _ = attack_and_collect_blocks(&mut engine, ogre, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert!(!is_tapped(&engine, ogre));
    assert_eq!(engine.state().players[1].life, 16);

    // Cycle back to p0's main: upkeep draws an extra card (1 upkeep + 1 draw step).
    let lib_before = library_size(&engine, p0);
    reach_their_main_phase(&mut engine, p1);
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(library_size(&engine, p0), lib_before - 2);

    // Bolt our own equipped Gray Ogre (4/2 -> lethal 3 damage); Amulet transfers to p1.
    tap_all_mana_but(&mut engine, p0, Some(plains()));
    cast_with_floating(&mut engine, p0, lightning_bolt());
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
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(amulet).unwrap().controller, p1);

    // p1 can now equip Amulet to their own creature and draw on p1's upkeep.
    reach_their_main_phase(&mut engine, p1);
    let giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");
    tap_all_mana(&mut engine, p1);
    activate(&mut engine, p1, avarice_amulet(), 0);
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, giant), (5, 3));

    let p1_lib_before = library_size(&engine, p1);
    assert!(walk_to_own_main(&mut engine, p0));
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(library_size(&engine, p1), p1_lib_before - 2);
}
