//! `cards/sorceries/promo_w4/grapeshot.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;
use baylee_engine::choice::TargetPrompt;

// oracle_id = "ebd2d760-5ad8-4027-b124-171822f3edfe"
fn grapeshot() -> CardIndex {
    card_index("ebd2d760-5ad8-4027-b124-171822f3edfe")
}

/// `Grapeshot` (`{1}{R}`, Storm): copies itself for each spell cast earlier
/// this turn, allowing each copy to take a new target or keep the original.
#[test]
fn grapeshot_storm_copies_can_retarget_creature_or_hit_original_player() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain()])
        .battlefield(1, &[index::LLANOWAR_ELVES])
        .hand(0, &[index::ORNITHOPTER, index::ORNITHOPTER, grapeshot()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_elf = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();

    // Cast two {0} spells before Grapeshot -> storm count 2.
    for _ in 0..2 {
        cast_with_floating(&mut engine, p0, index::ORNITHOPTER);
        pass_until(&mut engine, stack_is_empty);
    }

    cast_from_hand(&mut engine, p0, grapeshot());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();

    // Resolve storm trigger: retarget copy 1 to P1's 1/1 Elf; keep copy 2 on P1.
    let mut retargets = 0_u32;
    for _ in 0..200 {
        if stack_is_empty(&engine) && matches!(engine.pending(), Pending::Priority { .. }) {
            break;
        }
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseTargets {
                player,
                min: 0,
                reason: TargetPrompt::Retarget { .. },
                ..
            } => {
                retargets += 1;
                let action = if retargets == 1 {
                    PlayerAction::ChooseTargets {
                        objects: vec![p1_elf],
                        players: vec![],
                    }
                } else {
                    PlayerAction::ChooseTargets {
                        objects: vec![],
                        players: vec![],
                    }
                };
                engine.apply(player, action).unwrap();
            }
            other => panic!("unexpected prompt during Grapeshot storm: {other:?}"),
        }
    }
    assert_eq!(retargets, 2, "storm created exactly 2 copies");
    assert!(
        in_graveyard(&engine, p1, index::LLANOWAR_ELVES).is_some(),
        "retargeted copy killed P1's 1/1 Llanowar Elves"
    );
    assert_eq!(
        engine.state().players[1].life,
        18,
        "original + kept copy dealt 2 damage to P1"
    );
}
