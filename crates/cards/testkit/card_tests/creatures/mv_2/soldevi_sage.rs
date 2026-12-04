//! `cards/creatures/mv_2/soldevi_sage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn soldevi_sage() -> CardIndex {
    card_index("1f612df3-53b6-4317-9d63-1f903ee3f0c4")
}

/// Soldevi Sage requires two distinct lands you control.
#[test]
fn soldevi_sage_cannot_pay_with_only_one_land() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[soldevi_sage(), island()])
        .battlefield(1, &[island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sage = on_battlefield(&engine, p0, soldevi_sage()).unwrap();
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    let library_before = engine.state().zones.list(ZoneLocation::Library(p0)).len();
    let lands_before = all_on_battlefield(&engine, p0, island()).len();
    assert_eq!(lands_before, 1);

    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("priority, got {:?}", engine.pending())
    };
    assert!(
        !legal.abilities.iter().any(|(source, _)| *source == sage),
        "the opponent's Island cannot be sacrificed to cover the cost"
    );
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::ActivateAbility {
                    source: sage,
                    ability_index: 0,
                },
            )
            .is_err()
    );
    assert_eq!(
        all_on_battlefield(&engine, p0, island()).len(),
        lands_before
    );
    assert!(!is_tapped(&engine, sage));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).len(),
        library_before
    );
}
