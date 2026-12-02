//! `cards/artifacts/mv_5/debris_field_crusher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn debris_field_crusher() -> CardIndex {
    card_index("db0894e1-2644-48d4-8de4-8cc43e940bc1")
}

/// Debris Field Crusher (db0894e1-2644-48d4-8de4-8cc43e940bc1) — {4}{R} Artifact — Spacecraft (1/5):
/// "When this Spacecraft enters, it deals 3 damage to any target."
/// "Station"
/// "8+ | Flying"
/// "{1}{R}: This Spacecraft gets +2/+0 until end of turn."
#[test]
fn debris_field_crusher_bolts_on_etb_and_unlocks_firebreathing_at_eight_plus() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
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
                mountain(),
                hill_giant(),
            ],
        )
        .hand(0, &[debris_field_crusher()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_life_before = engine.state().players[1].life;
    let giant = on_battlefield(&engine, p0, hill_giant()).unwrap();

    // Cast Debris Field Crusher and deal 3 ETB damage to p1.
    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, debris_field_crusher());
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

    let crusher = on_battlefield(&engine, p0, debris_field_crusher()).unwrap();
    assert_eq!(engine.state().players[1].life, p1_life_before - 3);

    // At 5 counters (< 8+), firebreathing (ability 4) is locked; Station with Hill Giant -> 8!
    set_counters(&mut engine, crusher, CounterKind::Charge, 5);
    if let Pending::Priority { legal, .. } = engine.pending() {
        assert!(
            !legal.abilities.contains(&(crusher, 4)),
            "8+ pump ability must stay locked below 8 charge counters"
        );
    }
    activate(&mut engine, p0, debris_field_crusher(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, crusher, CounterKind::Charge), 8);
    assert_eq!(pt(&engine, crusher), (1, 5));
    assert!(keywords(&engine, crusher).contains(KeywordSet::FLYING));

    // Remaining floating {R}{R} pays {1}{R} once -> 3/5 until end of turn!
    activate(&mut engine, p0, debris_field_crusher(), 4);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, crusher), (3, 5));
}
