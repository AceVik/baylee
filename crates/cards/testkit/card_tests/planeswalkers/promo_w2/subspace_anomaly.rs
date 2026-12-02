//! `cards/sets/2026-q4/src/trk/subspace_anomaly.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn subspace_anomaly() -> CardIndex {
    card_index("1a28a83a-de27-4aaa-b35f-1e7075fc1e43")
}

#[test]
fn subspace_anomaly_taps_for_c_makes_two_officers_and_creates_tapped_new_planet() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(7_300, forest())
        .hand(0, &[subspace_anomaly()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, subspace_anomaly());
    assert!(!entered_tapped(&engine, land));

    activate(&mut engine, p0, subspace_anomaly(), 0);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );

    cross_into_the_next_own_main(&mut engine, p0);
    float_mana(&mut engine, p0, ManaColor::White, 1);
    float_mana(&mut engine, p0, ManaColor::Colorless, 4);
    activate(&mut engine, p0, subspace_anomaly(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, subspace_anomaly()).is_some());
    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 3);

    let officers: Vec<ObjectId> = tokens
        .iter()
        .copied()
        .filter(|&id| types(&engine, id).contains(TypeSet::CREATURE))
        .collect();
    let planets: Vec<ObjectId> = tokens
        .iter()
        .copied()
        .filter(|&id| types(&engine, id).contains(TypeSet::LAND))
        .collect();
    assert_eq!(officers.len(), 2);
    assert_eq!(planets.len(), 1);
    assert_eq!(pt(&engine, officers[0]), (1, 1));
    let o_chars = engine
        .state()
        .object(officers[0])
        .unwrap()
        .characteristics();
    assert!(o_chars.colors.contains(baylee_core::color::Color::Red));
    assert!(
        o_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::OFFICER)
    );

    assert_tapped_new_planet_makes_any_color(&mut engine, p0, planets[0]);
}
