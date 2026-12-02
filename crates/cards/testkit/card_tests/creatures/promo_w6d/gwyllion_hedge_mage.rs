//! Behavioral tests for Gwyllion Hedge-Mage.

#[allow(clippy::wildcard_imports)]
use super::*;

fn gwyllion_hedge_mage() -> CardIndex {
    card_index("b89b285d-62d3-4013-b881-23f0f236337d")
}

#[test]
fn gwyllion_hedge_mage_checks_plains_and_swamps_counts() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), swamp(), swamp()])
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[gwyllion_hedge_mage()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, PlayerId::new(1), gray_ogre()).expect("ogre on board");
    cast_from_hand(&mut engine, p0, gwyllion_hedge_mage());

    for _ in 0..32 {
        match engine.pending().clone() {
            Pending::ChooseTargets { player, .. } => {
                aim_at(&mut engine, player, ogre);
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

    assert!(on_battlefield(&engine, p0, gwyllion_hedge_mage()).is_some());
    assert_eq!(tokens_of(&engine, p0).len(), 1);
    assert_eq!(pt(&engine, tokens_of(&engine, p0)[0]), (1, 1));
    assert_eq!(counters_on(&engine, ogre, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, ogre), (1, 1));
}

#[test]
fn gwyllion_hedge_mage_skips_unmet_land_thresholds() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), swamp()])
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[gwyllion_hedge_mage()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, PlayerId::new(1), gray_ogre()).expect("ogre on board");
    cast_from_hand(&mut engine, p0, gwyllion_hedge_mage());
    pass_until(&mut engine, stack_is_empty);

    // 2 Plains + 1 Swamp: token trigger resolves, Swamp trigger does not fire.
    assert_eq!(tokens_of(&engine, p0).len(), 1);
    assert_eq!(counters_on(&engine, ogre, CounterKind::M1M1), 0);
}
