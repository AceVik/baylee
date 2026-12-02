//! `cards/artifacts/.../skeleton_key.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn skeleton_key() -> CardIndex {
    card_index("328834f6-1f49-417a-a2d6-d430b8dca177")
}

/// Equipped creature has skulk (blocked only by equal or lesser power) and
/// loots when dealing combat damage to a player.
#[test]
fn skeleton_key_grants_skulk_and_optional_loot_on_combat_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[skeleton_key(), gray_ogre(), plains(), plains()])
        .battlefield(1, &[hill_giant(), llanowar_elves()])
        .hand(0, &[plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let big = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");
    let small = on_battlefield(&engine, p1, llanowar_elves()).expect("Elves on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, skeleton_key(), 0);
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

    assert!(keywords(&engine, ogre).contains(KeywordSet::SKULK));

    let blocks = attack_and_collect_blocks(&mut engine, ogre, p1);
    let can_block = |id: ObjectId| {
        blocks
            .iter()
            .any(|opt| opt.blocker == id && opt.attackers.contains(&ogre))
    };
    assert!(!can_block(big), "3-power Hill Giant cannot block skulk 2/2");
    assert!(can_block(small), "1-power Llanowar Elves can block");

    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    let lib_before = library_size(&engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    let Pending::ChooseCards {
        prompt, options, ..
    } = engine.pending().clone()
    else {
        panic!("expected discard prompt");
    };
    assert_eq!(prompt, ChoicePrompt::Discard);
    let discarded = options[0];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discarded],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[1].life, 18);
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before
    );
    assert_eq!(
        engine.state().object(discarded).unwrap().zone,
        Zone::Graveyard
    );
}
