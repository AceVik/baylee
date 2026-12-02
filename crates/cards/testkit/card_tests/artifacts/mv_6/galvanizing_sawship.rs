//! `cards/artifacts/mv_6/galvanizing_sawship.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn galvanizing_sawship() -> CardIndex {
    card_index("dfe8f77a-cc26-438b-92ae-2ca7a91f813b")
}

/// Galvanizing Sawship (dfe8f77a-cc26-438b-92ae-2ca7a91f813b) — {5}{R} Artifact — Spacecraft (6/5):
/// "Station"
/// "3+ | Flying, haste"
///
/// Casts Galvanizing Sawship, stations it immediately with a 3-power Hill Giant,
/// and attacks for 6 flying haste combat damage on the very turn it entered!
#[test]
fn galvanizing_sawship_stations_for_three_and_attacks_same_turn_with_flying_and_haste() {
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
                hill_giant(),
            ],
        )
        .hand(0, &[galvanizing_sawship()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p0, hill_giant()).unwrap();
    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, galvanizing_sawship());
    pass_until(&mut engine, stack_is_empty);

    let sawship = on_battlefield(&engine, p0, galvanizing_sawship()).unwrap();
    activate(&mut engine, p0, galvanizing_sawship(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, sawship, CounterKind::Charge), 3);
    assert_eq!(pt(&engine, sawship), (6, 5));
    assert!(keywords(&engine, sawship).contains(KeywordSet::FLYING.union(KeywordSet::HASTE)));

    let p1_life_before = engine.state().players[1].life;
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(sawship, Defender::Player(p1))],
            },
        )
        .unwrap();
    assert!(walk_to_own_main(&mut engine, p1));
    assert_eq!(
        engine.state().players[1].life,
        p1_life_before - 6,
        "stationed Sawship attacks on entry turn via haste for 6 damage"
    );
}
