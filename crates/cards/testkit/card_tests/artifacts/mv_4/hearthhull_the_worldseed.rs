//! `cards/artifacts/mv_4/hearthhull_the_worldseed.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hearthhull_the_worldseed() -> CardIndex {
    card_index("8d6f82d9-5c5b-4c41-8857-c0936f2d894c")
}

/// Hearthhull, the Worldseed (8d6f82d9-5c5b-4c41-8857-c0936f2d894c) — {1}{B}{R}{G} Legendary Artifact — Spacecraft (6/7):
/// "Station"
/// "2+ | {1}, {T}, Sacrifice a land: Draw two cards. You may play an additional land this turn."
/// "8+ | Flying, vigilance, haste"
/// "Whenever you sacrifice a land, each opponent loses 2 life."
#[test]
fn hearthhull_draws_grants_extra_land_drop_and_drains_on_land_sacrifice_at_eight_plus() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[hearthhull_the_worldseed(), forest(), forest(), hill_giant()],
        )
        .hand(0, &[forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hull = on_battlefield(&engine, p0, hearthhull_the_worldseed()).unwrap();
    let giant = on_battlefield(&engine, p0, hill_giant()).unwrap();

    // At 1 counter (< 2+), ability 1 is locked.
    set_counters(&mut engine, hull, CounterKind::Charge, 1);
    if let Pending::Priority { legal, .. } = engine.pending() {
        assert!(!legal.abilities.contains(&(hull, 1)));
    }

    // Station from 5 -> 8 via Hill Giant: unlocks 2+ activation AND 8+ creature/keywords/sacrifice drain.
    set_counters(&mut engine, hull, CounterKind::Charge, 5);
    activate(&mut engine, p0, hearthhull_the_worldseed(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, hull, CounterKind::Charge), 8);
    assert_eq!(pt(&engine, hull), (6, 7));
    assert!(
        keywords(&engine, hull).contains(
            KeywordSet::FLYING
                .union(KeywordSet::VIGILANCE)
                .union(KeywordSet::HASTE)
        )
    );

    // Play first land of turn, then pay {1}, {T}, Sacrifice a land on Hearthhull.
    let first_land = play_land(&mut engine, p0, forest());
    activate(&mut engine, p0, forest(), 0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    let p1_life_before = engine.state().players[1].life;

    activate(&mut engine, p0, hearthhull_the_worldseed(), 1);
    let Pending::ChooseCards { prompt, .. } = engine.pending() else {
        panic!("expected CostSacrifice prompt, got {:?}", engine.pending());
    };
    assert_eq!(*prompt, ChoicePrompt::CostSacrifice);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![first_land],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().players[1].life,
        p1_life_before - 2,
        "8+ land-sacrifice trigger drains opponent for 2 life"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 2,
        "2+ ability draws two cards"
    );
    // Extra land drop allows playing a second Forest this turn!
    let second_land = play_land(&mut engine, p0, forest());
    assert_eq!(
        engine.state().object(second_land).unwrap().zone,
        Zone::Battlefield
    );
}
