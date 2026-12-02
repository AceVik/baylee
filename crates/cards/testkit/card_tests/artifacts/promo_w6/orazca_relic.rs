//! Orazca Relic behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn orazca_relic() -> CardIndex {
    card_index("48b84b58-1a06-4bb4-be1f-ad3ca69e66dc")
}

#[test]
fn orazca_relic_taps_for_colorless_and_sacrifices_for_life_draw_with_citys_blessing() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                orazca_relic(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
            ],
        )
        .hand(0, &[island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let relic = on_battlefield(&engine, p0, orazca_relic()).expect("Orazca Relic on board");

    // With 9 permanents (no city's blessing), sacrifice ability is gated off.
    assert!(!engine.state().players[0].citys_blessing);
    assert!(!ability_offered(&engine, relic, 1));
    activate(&mut engine, p0, orazca_relic(), 0);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );

    // Next own turn: untap Relic and play a 10th permanent to ascend.
    assert!(walk_to_own_main(&mut engine, p0));
    play_land(&mut engine, p0, island());
    assert!(
        engine.state().players[0].citys_blessing,
        "ascend grants city's blessing at 10"
    );
    assert!(ability_offered(&engine, relic, 1));

    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut engine, p0, orazca_relic(), 1);
    assert!(
        on_battlefield(&engine, p0, orazca_relic()).is_none(),
        "sacrificed as cost"
    );
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[0].life, 23);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
}
