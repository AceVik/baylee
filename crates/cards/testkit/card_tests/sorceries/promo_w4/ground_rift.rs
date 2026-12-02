//! `cards/sorceries/promo_w4/ground_rift.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::choice::TargetPrompt;

// oracle_id = "c1f7d451-ca70-403d-81bf-8822876d1a54"
fn ground_rift() -> CardIndex {
    card_index("c1f7d451-ca70-403d-81bf-8822876d1a54")
}

/// `Ground Rift` (`{R}`, Storm): stops target creature without flying from
/// blocking this turn (excluding fliers), and its storm copies can retarget
/// additional nonflying creatures.
#[test]
fn ground_rift_stops_nonfliers_from_blocking_with_storm_copy() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), index::GRIZZLY_BEARS])
        .battlefield(1, &[index::GRIZZLY_BEARS, index::HILL_GIANT, serra_angel()])
        .hand(0, &[index::ORNITHOPTER, ground_rift()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let my_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let p1_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let p1_giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let p1_angel = on_battlefield(&engine, p1, serra_angel()).unwrap();

    // Cast Ornithopter ({0}) -> storm count 1.
    cast_with_floating(&mut engine, p0, index::ORNITHOPTER);
    pass_until(&mut engine, stack_is_empty);

    cast_from_hand(&mut engine, p0, ground_rift());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected target choice for Ground Rift, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&p1_bears) && options.contains(&p1_giant));
    assert!(
        !options.contains(&p1_angel),
        "creature with flying cannot be targeted by Ground Rift"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_bears],
                players: vec![],
            },
        )
        .unwrap();

    // Resolve storm trigger and redirect the copy onto P1's Hill Giant.
    let mut retargeted = false;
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
                options,
                min: 0,
                reason: TargetPrompt::Retarget { .. },
                ..
            } => {
                assert!(!options.contains(&p1_angel));
                assert!(options.contains(&p1_giant));
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseTargets {
                            objects: vec![p1_giant],
                            players: vec![],
                        },
                    )
                    .unwrap();
                retargeted = true;
            }
            other => panic!("unexpected prompt during Ground Rift storm: {other:?}"),
        }
    }
    assert!(retargeted, "storm copy retargeted to Hill Giant");

    let offer = lk::attack(&mut engine, &[my_bears]);
    assert!(!lk::may_block(&offer, p1_bears, my_bears));
    assert!(!lk::may_block(&offer, p1_giant, my_bears));
    assert!(
        lk::may_block(&offer, p1_angel, my_bears),
        "flying Serra Angel can still block"
    );
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);

    reach_their_main_phase(&mut engine, p1);
    assert!(!keywords(&engine, p1_bears).contains(KeywordSet::CANT_BLOCK));
    assert!(!keywords(&engine, p1_giant).contains(KeywordSet::CANT_BLOCK));
}
