#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::CHAMBER_SENTRY;

#[test]
fn chamber_sentry_enters_with_converge_counters_and_deals_x_damage_with_x_mana_and_counters() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[plains(), island(), mountain()])
        .hand(0, &[CHAMBER_SENTRY])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Chamber Sentry for X=3 using W, U, R -> enters with 3 +1/+1 counters.
    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, CHAMBER_SENTRY);
    engine.apply(p0, PlayerAction::ChooseNumber(3)).unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));

    let sentry = on_battlefield(&engine, p0, CHAMBER_SENTRY).unwrap();
    assert_eq!(
        engine
            .state()
            .object(sentry)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        3
    );

    // Advance to turn 3 so Chamber Sentry has no summoning sickness and lands untap.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3
            && e.state().turn.active == p0
            && e.state().turn.step == baylee_engine::turn::Step::Main
    });
    tap_all_mana(&mut engine, p0); // 3 mana available, choose X=2 so Sentry stays alive as 1/1.
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: sentry,
                ability_index: 0,
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));

    assert_eq!(engine.state().players[1].life, 18);
    assert_eq!(
        engine
            .state()
            .object(sentry)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );
}
