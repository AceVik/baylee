//! `cards/sorceries/promo_w4/siege_of_towers.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_engine::choice::{NumberPrompt, TargetPrompt};

// oracle_id = "d8eb0897-0d2f-4f2d-a09b-87d57d5a0fa9"
fn siege_of_towers() -> CardIndex {
    card_index("d8eb0897-0d2f-4f2d-a09b-87d57d5a0fa9")
}

/// `Siege of Towers` (`{1}{R}`, Replicate `{1}{R}`): indefinitely turns target
/// Mountain (excluding non-Mountains) into a 3/1 creature that is still a land,
/// and replicates to animate additional Mountains.
#[test]
fn siege_of_towers_indefinitely_animates_replicated_mountains_into_3_1_lands() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), mountain(), forest()],
        )
        .hand(0, &[siege_of_towers()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mtns = all_on_battlefield(&engine, p0, mountain());
    let p0_forest = on_battlefield(&engine, p0, forest()).unwrap();

    tap_mana_where(&mut engine, p0, |id| mtns.contains(&id));
    cast_with_floating(&mut engine, p0, siege_of_towers());
    let Pending::ChooseNumber {
        player,
        min,
        max,
        reason,
    } = engine.pending().clone()
    else {
        panic!("expected Replicate prompt, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max), (p0, 0, 1));
    assert!(matches!(reason, NumberPrompt::Replicate { .. }));

    engine.apply(p0, PlayerAction::ChooseNumber(1)).unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected Mountain target choice, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&mtns[0]) && options.contains(&mtns[1]));
    assert!(
        !options.contains(&p0_forest),
        "non-Mountain Forest cannot be targeted by Siege of Towers"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![mtns[0]],
                players: vec![],
            },
        )
        .unwrap();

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
                min: 0,
                reason: TargetPrompt::Retarget { .. },
                ..
            } => {
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseTargets {
                            objects: vec![mtns[1]],
                            players: vec![],
                        },
                    )
                    .unwrap();
                retargeted = true;
            }
            other => panic!("unexpected prompt during Siege of Towers: {other:?}"),
        }
    }
    assert!(retargeted, "replicated copy retargeted to second Mountain");

    for &mtn in &[mtns[0], mtns[1]] {
        let types = engine.state().object(mtn).unwrap().characteristics().types;
        assert!(types.contains(TypeSet::CREATURE) && types.contains(TypeSet::LAND));
        assert_eq!(pt(&engine, mtn), (3, 1));
    }
    assert!(
        !engine
            .state()
            .object(mtns[2])
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE),
        "untargeted Mountain stays a noncreature land"
    );

    // Effect has indefinite duration: both Mountains remain 3/1 creatures on future turns.
    reach_their_main_phase(&mut engine, p1);
    for &mtn in &[mtns[0], mtns[1]] {
        let types = engine.state().object(mtn).unwrap().characteristics().types;
        assert!(types.contains(TypeSet::CREATURE) && types.contains(TypeSet::LAND));
        assert_eq!(pt(&engine, mtn), (3, 1));
    }
}
