//! `cards/sorceries/promo_w4/volcanic_awakening.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;
use baylee_engine::choice::TargetPrompt;

// oracle_id = "2145329d-49df-4f4a-b7d7-3cc2f64639d3"
fn volcanic_awakening() -> CardIndex {
    card_index("2145329d-49df-4f4a-b7d7-3cc2f64639d3")
}

/// `Volcanic Awakening` (`{4}{R}{R}`, Storm): destroys target land and creates
/// storm copies that can be retargeted to destroy additional lands.
#[test]
fn volcanic_awakening_storm_copies_destroy_multiple_lands() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[plains(), island(), forest()])
        .hand(
            0,
            &[index::ORNITHOPTER, index::ORNITHOPTER, volcanic_awakening()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = on_battlefield(&engine, p1, plains()).unwrap();
    let p1_island = on_battlefield(&engine, p1, island()).unwrap();
    let p1_forest = on_battlefield(&engine, p1, forest()).unwrap();

    // Cast two {0} spells before Volcanic Awakening -> storm count 2.
    for _ in 0..2 {
        cast_with_floating(&mut engine, p0, index::ORNITHOPTER);
        pass_until(&mut engine, stack_is_empty);
    }

    cast_from_hand(&mut engine, p0, volcanic_awakening());
    aim_at(&mut engine, p0, p1_plains);

    let mut copy_targets = [p1_island, p1_forest].into_iter();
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
                let land = copy_targets.next().expect("two storm copies");
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseTargets {
                            objects: vec![land],
                            players: vec![],
                        },
                    )
                    .unwrap();
            }
            other => panic!("unexpected prompt during Volcanic Awakening: {other:?}"),
        }
    }
    assert!(
        copy_targets.next().is_none(),
        "both storm copies retargeted"
    );

    assert!(in_graveyard(&engine, p1, plains()).is_some());
    assert!(in_graveyard(&engine, p1, island()).is_some());
    assert!(in_graveyard(&engine, p1, forest()).is_some());
    assert!(lands_of(&engine, p1).is_empty());
}
