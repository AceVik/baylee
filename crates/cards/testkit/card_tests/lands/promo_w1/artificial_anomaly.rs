//! `cards/sets/2026-q4/src/trk/artificial_anomaly.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn artificial_anomaly() -> CardIndex {
    card_index("7e550295-eaf4-4962-bc52-261d7c2d71ae")
}

#[test]
fn artificial_anomaly_taps_for_c_drains_opponents_and_creates_tapped_new_planet() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::table(6_230, forest(), 3)
        .hand(0, &[artificial_anomaly()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, artificial_anomaly());
    assert!(!entered_tapped(&engine, land));

    activate(&mut engine, p0, artificial_anomaly(), 0);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );
    assert!(is_tapped(&engine, land));

    cross_into_the_next_own_main(&mut engine, p0);
    assert!(!is_tapped(&engine, land));

    // Insufficient mana ({2}{B}) cannot pay {3}{B}.
    float_mana(&mut engine, p0, ManaColor::Black, 1);
    float_mana(&mut engine, p0, ManaColor::Colorless, 2);
    assert!(!priority_offer(&engine).abilities.contains(&(land, 1)));

    // Full cost {3}{B}: sacrifices itself, drains each opponent 2, makes tapped New Planet.
    float_mana(&mut engine, p0, ManaColor::Colorless, 1);
    activate(&mut engine, p0, artificial_anomaly(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, artificial_anomaly()).is_none());
    assert!(in_graveyard(&engine, p0, artificial_anomaly()).is_some());
    assert_eq!(engine.state().players[0].life, 22);
    assert_eq!(engine.state().players[1].life, 18);
    assert_eq!(engine.state().players[2].life, 18);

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
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Red),
        1
    );
}
