//! Behavioral tests for Noggle Hedge-Mage.

#[allow(clippy::wildcard_imports)]
use super::*;

fn noggle_hedge_mage() -> CardIndex {
    card_index("16069935-4aeb-481f-98f2-46387775540f")
}

#[test]
fn noggle_hedge_mage_taps_two_permanents_and_burns_with_both_land_counts() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), mountain(), mountain()])
        .battlefield(1, &[gray_ogre(), llanowar_elves()])
        .hand(0, &[noggle_hedge_mage()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre on board");
    let opp_elf = on_battlefield(&engine, p1, llanowar_elves()).expect("elf on board");
    cast_from_hand(&mut engine, p0, noggle_hedge_mage());

    for _ in 0..32 {
        match engine.pending().clone() {
            Pending::ChooseTargets {
                player,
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
                    engine
                        .apply(
                            player,
                            PlayerAction::ChooseTargets {
                                objects: vec![opp_ogre, opp_elf],
                                players: vec![],
                            },
                        )
                        .unwrap();
                }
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

    assert!(is_tapped(&engine, opp_ogre));
    assert!(is_tapped(&engine, opp_elf));
    assert_eq!(engine.state().players[1].life, 18);
}

#[test]
fn noggle_hedge_mage_skips_island_trigger_below_two_islands() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[island(), mountain(), mountain()])
        .battlefield(1, &[gray_ogre(), llanowar_elves()])
        .hand(0, &[noggle_hedge_mage()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre on board");
    cast_from_hand(&mut engine, p0, noggle_hedge_mage());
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

    assert!(!is_tapped(&engine, opp_ogre));
    assert_eq!(engine.state().players[1].life, 18);
}
