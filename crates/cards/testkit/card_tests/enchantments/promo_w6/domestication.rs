//! Tests for `Domestication` (`86da33ac-f8ac-48c8-a50b-22fd761dff8f`).
use super::*;

fn domestication() -> CardIndex {
    card_index("86da33ac-f8ac-48c8-a50b-22fd761dff8f")
}

#[test]
fn domestication_steals_until_end_step_with_power_four_or_more() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(612, island())
        .battlefield(0, &[island(), island(), island(), island(), forest()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[domestication(), giant_growth()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    tap_all_mana_but(&mut engine, p0, Some(forest()));
    cast_with_floating(&mut engine, p0, domestication());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(bears).unwrap().controller, p0);

    // At 2 power (< 4), Domestication stays through Turn 1 end step.
    w6_advance_to_turn_main(&mut engine, 3, p0);
    assert!(on_battlefield(&engine, p0, domestication()).is_some());
    assert_eq!(engine.state().object(bears).unwrap().controller, p0);

    // Pump to 5 power -> sacrificed at Turn 3 end step, returning control to P1.
    cast_from_hand(&mut engine, p0, giant_growth());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, bears), (5, 5));

    w6_advance_to_turn_main(&mut engine, 4, p1);
    assert!(in_graveyard(&engine, p0, domestication()).is_some());
    assert_eq!(engine.state().object(bears).unwrap().controller, p1);
}
