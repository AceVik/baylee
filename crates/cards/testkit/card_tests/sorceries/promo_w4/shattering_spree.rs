//! `cards/sorceries/promo_w4/shattering_spree.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;
use baylee_engine::choice::{NumberPrompt, TargetPrompt};

// oracle_id = "fe725b27-49ef-41bc-91f9-9cd9871ad863"
fn shattering_spree() -> CardIndex {
    card_index("fe725b27-49ef-41bc-91f9-9cd9871ad863")
}

/// `Shattering Spree` (`{R}`, Replicate `{R}`): destroys target artifact
/// (excluding nonartifacts) and copies itself for each replicate payment so
/// redirected copies destroy multiple artifacts.
#[test]
fn shattering_spree_replicates_to_destroy_three_artifacts() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .battlefield(
            1,
            &[
                sol_ring(),
                index::ORNITHOPTER,
                index::MIND_S_EYE,
                index::GRIZZLY_BEARS,
            ],
        )
        .hand(0, &[shattering_spree()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    let thopter = on_battlefield(&engine, p1, index::ORNITHOPTER).unwrap();
    let eye = on_battlefield(&engine, p1, index::MIND_S_EYE).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, shattering_spree());
    let Pending::ChooseNumber {
        player,
        min,
        max,
        reason,
    } = engine.pending().clone()
    else {
        panic!("expected Replicate prompt, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max), (p0, 0, 2));
    assert!(matches!(reason, NumberPrompt::Replicate { .. }));

    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected artifact target choice, got {:?}",
            engine.pending()
        );
    };
    assert!(
        !options.contains(&bears),
        "nonartifact creature cannot be targeted by Shattering Spree"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ring],
                players: vec![],
            },
        )
        .unwrap();

    let mut copy_targets = [thopter, eye].into_iter();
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
                let next_target = copy_targets.next().expect("two replicated copies");
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseTargets {
                            objects: vec![next_target],
                            players: vec![],
                        },
                    )
                    .unwrap();
            }
            other => panic!("unexpected prompt during Shattering Spree: {other:?}"),
        }
    }
    assert!(copy_targets.next().is_none(), "both copies retargeted");

    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());
    assert!(in_graveyard(&engine, p1, index::ORNITHOPTER).is_some());
    assert!(in_graveyard(&engine, p1, index::MIND_S_EYE).is_some());
    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_some());
}
