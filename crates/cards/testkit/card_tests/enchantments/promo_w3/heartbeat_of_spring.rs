//! `cards/2004/src/chk/heartbeat_of_spring.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn heartbeat_of_spring() -> CardIndex {
    card_index("f15911a5-f597-452e-a015-b115339f28fc")
}

/// `Heartbeat of Spring` ({2}{G}, Enchantment):
/// Whenever any player taps a land for mana, that player adds one additional
/// mana of any type that land produced (non-land mana sources are unaffected).
#[test]
fn heartbeat_of_spring_doubles_lands_for_all_players_not_artifacts() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[heartbeat_of_spring(), forest(), sol_ring()])
        .battlefield(1, &[mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_forest = on_battlefield(&engine, p0, forest()).unwrap();
    let ring = on_battlefield(&engine, p0, sol_ring()).unwrap();
    let p1_mtn = on_battlefield(&engine, p1, mountain()).unwrap();

    // P0 taps Forest -> gets {G}{G} immediately.
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: p0_forest })
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        2
    );
    assert!(stack_is_empty(&engine));

    // P0 taps Sol Ring (artifact, not a land) -> adds {C}{C} only (still 2 mana added, total 4).
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: ring,
                ability_index: 0,
            },
        )
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        2
    );

    // P1 taps Mountain on P1's main phase -> P1 gets {R}{R} and P0 gets 0.
    reach_their_main_phase(&mut engine, p1);
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: p1_mtn })
        .unwrap();
    assert_eq!(
        engine.state().players[1]
            .mana_pool
            .available(ManaColor::Red),
        2
    );
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);
}
