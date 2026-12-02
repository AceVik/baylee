//! Tests for `Boar Umbra` (`75e4448b-5bd7-4ed4-8db8-820cd6d04c12`).
use super::*;

fn boar_umbra() -> CardIndex {
    card_index("75e4448b-5bd7-4ed4-8db8-820cd6d04c12")
}

#[test]
fn boar_umbra_pumps_three_three_and_absorbs_destroy_removing_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(604, forest())
        .battlefield(0, &[forest(), forest(), forest(), grizzly_bears()])
        .battlefield(1, &[mountain(), mountain(), mountain(), forest()])
        .hand(0, &[boar_umbra()])
        .hand(1, &[lightning_bolt(), putrefy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w6_cast_aura(&mut engine, p0, boar_umbra(), bears);
    assert_eq!(pt(&engine, bears), (5, 5));

    // P1 deals 3 damage, then destroys via Putrefy -> umbra armor clears damage and saves Bears.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    aim_at(&mut engine, p1, bears);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(bears).unwrap().damage, 3);

    cast_with_floating(&mut engine, p1, putrefy());
    aim_at(&mut engine, p1, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, boar_umbra()).is_some());
    assert_eq!(engine.state().object(bears).unwrap().damage, 0);
}
