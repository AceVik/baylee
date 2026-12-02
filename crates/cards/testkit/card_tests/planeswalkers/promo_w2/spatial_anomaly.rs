//! `cards/sets/2026-q4/src/trk/spatial_anomaly.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn spatial_anomaly() -> CardIndex {
    card_index("a4f31512-a91c-42e0-9929-5069386c3c71")
}

#[test]
fn spatial_anomaly_taps_for_c_bolts_creature_for_two_and_creates_tapped_new_planet() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_290, forest())
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[spatial_anomaly()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre deployed");
    let land = play_land(&mut engine, p0, spatial_anomaly());
    assert!(!entered_tapped(&engine, land));

    activate(&mut engine, p0, spatial_anomaly(), 0);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );

    cross_into_the_next_own_main(&mut engine, p0);
    float_mana(&mut engine, p0, ManaColor::Red, 1);
    float_mana(&mut engine, p0, ManaColor::Colorless, 4);
    activate(&mut engine, p0, spatial_anomaly(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, spatial_anomaly()).is_some());
    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    assert_tapped_new_planet_makes_any_color(&mut engine, p0, tokens[0]);
}
