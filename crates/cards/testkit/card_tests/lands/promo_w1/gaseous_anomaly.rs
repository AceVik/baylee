//! `cards/sets/2026-q4/src/trk/gaseous_anomaly.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn gaseous_anomaly() -> CardIndex {
    card_index("1fb736bf-c9bd-45ab-86ce-7f138f1724b2")
}

#[test]
fn gaseous_anomaly_taps_for_c_draws_two_and_creates_tapped_new_planet() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(6_240, forest())
        .hand(0, &[gaseous_anomaly()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, gaseous_anomaly());
    assert!(!entered_tapped(&engine, land));

    activate(&mut engine, p0, gaseous_anomaly(), 0);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );

    cross_into_the_next_own_main(&mut engine, p0);
    assert!(!is_tapped(&engine, land));

    // Insufficient mana ({4}{U}) cannot pay {5}{U}.
    float_mana(&mut engine, p0, ManaColor::Blue, 1);
    float_mana(&mut engine, p0, ManaColor::Colorless, 4);
    assert!(!priority_offer(&engine).abilities.contains(&(land, 1)));

    // Full cost {5}{U}: sacrifices itself, draws 2 cards, creates tapped New Planet.
    float_mana(&mut engine, p0, ManaColor::Colorless, 1);
    let lib_before = library_size(&engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    activate(&mut engine, p0, gaseous_anomaly(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, gaseous_anomaly()).is_none());
    assert!(in_graveyard(&engine, p0, gaseous_anomaly()).is_some());
    assert_eq!(library_size(&engine, p0), lib_before - 2);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 2
    );

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    let planet = tokens[0];
    assert!(is_tapped(&engine, planet));
    assert!(types(&engine, planet).contains(TypeSet::LAND));
    assert!(
        engine
            .state()
            .object(planet)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::land::PLANET)
    );

    cross_into_the_next_own_main(&mut engine, p0);
    assert!(!is_tapped(&engine, planet));
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: planet,
                ability_index: 0,
            },
        )
        .unwrap();
    let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseColor, got {:?}", engine.pending());
    };
    assert!(
        [
            ManaColor::White,
            ManaColor::Blue,
            ManaColor::Black,
            ManaColor::Red,
            ManaColor::Green,
        ]
        .iter()
        .all(|c| options.contains(c))
    );
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Green))
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        1
    );
}
