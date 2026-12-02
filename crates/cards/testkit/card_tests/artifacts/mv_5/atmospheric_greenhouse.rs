//! `cards/artifacts/mv_5/atmospheric_greenhouse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn atmospheric_greenhouse() -> CardIndex {
    card_index("52c6afc6-aff1-46a8-b1ea-b183facec1ae")
}

/// Atmospheric Greenhouse (52c6afc6-aff1-46a8-b1ea-b183facec1ae) — {4}{G} Artifact — Spacecraft (5/4):
/// "When this Spacecraft enters, put a +1/+1 counter on each creature you control."
/// "Station"
/// "8+ | Flying, trample"
#[test]
fn atmospheric_greenhouse_bolsters_team_on_etb_and_stations_into_flying_trampler() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                hill_giant(),
                hill_giant(),
            ],
        )
        .hand(0, &[atmospheric_greenhouse()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giants: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .and_then(|o| o.card)
                .is_some_and(|c| c.index == hill_giant())
        })
        .collect();
    assert_eq!(giants.len(), 2);

    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, atmospheric_greenhouse());
    pass_until(&mut engine, stack_is_empty);

    let greenhouse = on_battlefield(&engine, p0, atmospheric_greenhouse()).unwrap();
    assert_eq!(
        counters_on(&engine, greenhouse, CounterKind::P1P1),
        0,
        "enters as non-creature artifact so does not put a +1/+1 counter on itself"
    );
    assert_eq!(pt(&engine, giants[0]), (4, 4));
    assert_eq!(pt(&engine, giants[1]), (4, 4));

    // Tap both 4/4 Hill Giants to Station: 4 + 4 = 8 charge counters -> 5/4 flying trample creature!
    for &g in &giants {
        activate(&mut engine, p0, atmospheric_greenhouse(), 0);
        engine
            .apply(p0, PlayerAction::ChooseObjects { objects: vec![g] })
            .unwrap();
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(counters_on(&engine, greenhouse, CounterKind::Charge), 8);
    assert!(
        engine
            .state()
            .object(greenhouse)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE)
    );
    assert_eq!(pt(&engine, greenhouse), (5, 4));
    assert!(keywords(&engine, greenhouse).contains(KeywordSet::FLYING.union(KeywordSet::TRAMPLE)));
}
