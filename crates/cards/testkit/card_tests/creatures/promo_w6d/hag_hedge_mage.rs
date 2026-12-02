//! Behavioral tests for Hag Hedge-Mage.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hag_hedge_mage() -> CardIndex {
    card_index("364e8bd6-52e5-4397-8d2a-10c4706e5a45")
}

#[test]
fn hag_hedge_mage_fires_both_swamp_and_forest_triggers() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), forest(), forest()])
        .hand(0, &[hag_hedge_mage(), giant_growth()])
        .hand(1, &[plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gg_gy = hand_to_graveyard(&mut engine, p0, giant_growth());
    let lib_before = library_size(&engine, p0);

    cast_from_hand(&mut engine, p0, hag_hedge_mage());

    for _ in 0..32 {
        match engine.pending().clone() {
            Pending::ChooseTargets {
                player,
                options,
                player_options,
                ..
            } => {
                if !player_options.is_empty() {
                    engine
                        .apply(
                            player,
                            PlayerAction::ChooseTargets {
                                objects: vec![],
                                players: vec![p1],
                            },
                        )
                        .unwrap();
                } else {
                    assert!(options.contains(&gg_gy));
                    aim_at(&mut engine, player, gg_gy);
                }
            }
            Pending::ChooseCards {
                player, options, ..
            } => {
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseObjects {
                            objects: vec![options[0]],
                        },
                    )
                    .unwrap();
            }
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            _ if stack_is_empty(&engine) => break,
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            other => panic!("unexpected pending: {other:?}"),
        }
    }

    assert!(in_graveyard(&engine, p1, plains()).is_some());
    assert!(in_hand(&engine, p1, plains()).is_none());
    assert_eq!(library_size(&engine, p0), lib_before + 1);
    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(p0))
            .last()
            .copied(),
        Some(gg_gy)
    );
}
