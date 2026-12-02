//! Behavioral tests for Auntie's Snitch.

#[allow(clippy::wildcard_imports)]
use super::*;

fn auntie_s_snitch() -> CardIndex {
    card_index("d2964a68-36d9-4b05-8f34-540969b410bf")
}

#[test]
fn auntie_s_snitch_cant_block_and_returns_from_graveyard_on_goblin_combat_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[festering_goblin(), auntie_s_snitch()])
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[auntie_s_snitch()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let snitch_bf = on_battlefield(&engine, p0, auntie_s_snitch()).expect("snitch on board");
    let goblin = on_battlefield(&engine, p0, festering_goblin()).expect("goblin on board");
    assert!(keywords(&engine, snitch_bf).contains(KeywordSet::CANT_BLOCK));

    hand_to_graveyard(&mut engine, p0, auntie_s_snitch());
    assert!(in_graveyard(&engine, p0, auntie_s_snitch()).is_some());

    // Goblin deals combat damage to p1 -> graveyard Auntie's Snitch triggers and returns.
    let blockers = attack_and_collect_blocks(&mut engine, goblin, p1);
    let _ = blockers;
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert!(in_hand(&engine, p0, auntie_s_snitch()).is_some());
    assert!(in_graveyard(&engine, p0, auntie_s_snitch()).is_none());

    // Opponent attacks on Turn 2; Auntie's Snitch on battlefield cannot block.
    reach_their_main_phase(&mut engine, p1);
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre on board");
    let opts = attack_and_collect_blocks(&mut engine, ogre, p0);
    assert!(!opts.iter().any(|b| b.blocker == snitch_bf));
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
}

#[test]
fn auntie_s_snitch_prowl_cost_unlocks_after_goblin_combat_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[festering_goblin(), swamp(), mountain()])
        .hand(0, &[auntie_s_snitch()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Only {1}{B} available: cannot cast Auntie's Snitch before Goblin combat damage.
    tap_all_mana(&mut engine, p0);
    let snitch = in_hand(&engine, p0, auntie_s_snitch()).expect("snitch in hand");
    assert!(!priority_offer(&engine).castable.contains(&snitch));

    let goblin = on_battlefield(&engine, p0, festering_goblin()).expect("goblin on board");
    let _ = attack_and_collect_blocks(&mut engine, goblin, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    // Mana empties between phases, so tap lands again if needed in SecondMain.
    tap_all_mana(&mut engine, p0);
    let offer = priority_offer(&engine);
    assert!(offer.castable.contains(&snitch));
    engine
        .apply(p0, PlayerAction::CastSpell { card: snitch })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let prowl = choose_cast_kind(&engine, CastModeKind::Alternative(0));
        engine.apply(p0, PlayerAction::ChooseMode(prowl)).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, auntie_s_snitch()).is_some());
}
