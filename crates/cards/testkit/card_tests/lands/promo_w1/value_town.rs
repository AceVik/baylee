//! `cards/sets/2024-q3/src/mb2/value_town.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn value_town() -> CardIndex {
    card_index("f4b47eff-88b0-49c0-b92a-286d083652f8")
}

#[test]
fn value_town_enters_tapped_and_taps_for_blue_or_red() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(6_330, forest()).hand(0, &[value_town()]).start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, value_town());
    assert!(entered_tapped(&engine, land));
    assert!(
        engine
            .state()
            .object(land)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::land::TOWN)
    );

    for color in [ManaColor::Blue, ManaColor::Red] {
        cross_into_the_next_own_main(&mut engine, p0);
        assert!(!is_tapped(&engine, land));
        activate(&mut engine, p0, value_town(), 0);
        let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
            panic!("expected ChooseColor, got {:?}", engine.pending());
        };
        assert!(options.contains(&ManaColor::Blue) && options.contains(&ManaColor::Red));
        assert_eq!(options.len(), 2);
        engine.apply(p0, PlayerAction::ChooseColor(color)).unwrap();
        assert_eq!(engine.state().players[0].mana_pool.available(color), 1);
    }
}

#[test]
fn take_a_trip_to_draws_two_damages_each_opponent_and_exiles_to_play_as_land() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::table(6_331, forest(), 3)
        .hand(0, &[value_town()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Blue, 1);
    float_mana(&mut engine, p0, ManaColor::Red, 1);
    float_mana(&mut engine, p0, ManaColor::Colorless, 4);

    let card = in_hand(&engine, p0, value_town()).expect("Value Town in hand");
    let lib_before = library_size(&engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    assert!(priority_offer(&engine).castable.contains(&card));
    engine.apply(p0, PlayerAction::CastSpell { card }).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 2);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
    assert_eq!(engine.state().players[0].life, 20);
    assert_eq!(engine.state().players[1].life, 18);
    assert_eq!(engine.state().players[2].life, 18);

    let exiled = engine.state().object(card).expect("exiled on adventure");
    assert_eq!(exiled.zone, Zone::Exile);
    assert_eq!(exiled.face_index, 0);
    assert!(baylee_engine::casting::adventure_permission(
        engine.state(),
        p0,
        card
    ));
    assert!(priority_offer(&engine).lands.contains(&card));

    engine.apply(p0, PlayerAction::PlayLand { card }).unwrap();
    let land = on_battlefield(&engine, p0, value_town()).expect("played from exile");
    assert!(entered_tapped(&engine, land));

    cross_into_the_next_own_main(&mut engine, p0);
    assert!(!is_tapped(&engine, land));
    activate(&mut engine, p0, value_town(), 0);
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Blue),
        1
    );
}
