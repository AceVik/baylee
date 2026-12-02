//! `cards/artifacts/.../orbs_of_warding.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn orbs_of_warding() -> CardIndex {
    card_index("c420d9c8-dc54-46b8-bd22-39c21019c3d7")
}

fn prodigal_sorcerer() -> CardIndex {
    card_index("5e961d15-5972-4e4b-9385-1cd7cd7c6bbe")
}

/// Gives you hexproof and prevents 1 damage from each creature source that
/// would deal combat or noncombat damage to you.
#[test]
fn orbs_of_warding_grants_hexproof_and_prevents_one_creature_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[orbs_of_warding(), gray_ogre()])
        .battlefield(1, &[hill_giant(), prodigal_sorcerer(), mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let p0_ogre = on_battlefield(&engine, p0, gray_ogre()).expect("p0 Gray Ogre on board");
    let opp_giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");
    let opp_tim =
        on_battlefield(&engine, p1, prodigal_sorcerer()).expect("Prodigal Sorcerer on board");

    // 1. Hexproof keeps p1's Lightning Bolt from targeting p0 (only p1 or creatures offered).
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Bolt targets");
    };
    assert!(!player_options.contains(&p0));
    assert!(options.contains(&p0_ogre));
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![p0_ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Attack with 3/3 Hill Giant -> 1 damage prevented, p0 loses 2 life (20 -> 18).
    let _ = attack_and_collect_blocks(&mut engine, opp_giant, p0);
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[0].life, 18);
}

/// Noncombat damage from a creature (like Prodigal Sorcerer) to you is also
/// prevented by 1, reducing 1 damage to 0.
#[test]
fn orbs_of_warding_prevents_one_noncombat_damage_from_a_creature() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[orbs_of_warding()])
        .battlefield(1, &[prodigal_sorcerer()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    activate(&mut engine, p1, prodigal_sorcerer(), 0);
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[0].life, 20);
}
