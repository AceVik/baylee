//! Tests for `Banewasp Affliction` (`c1cb870a-8c1f-435c-b678-e456c4d2d627`).
use super::*;

fn banewasp_affliction() -> CardIndex {
    card_index("c1cb870a-8c1f-435c-b678-e456c4d2d627")
}

#[test]
fn banewasp_affliction_drains_controller_equal_to_toughness_on_death() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(507, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), forest()])
        .battlefield(1, &[wall_of_swords()])
        .hand(0, &[banewasp_affliction(), putrefy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wall = on_battlefield(&engine, p1, wall_of_swords()).unwrap();
    w5_cast_aura(&mut engine, p0, banewasp_affliction(), wall);

    cast_from_hand(&mut engine, p0, putrefy());
    aim_at(&mut engine, p0, wall);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, wall_of_swords()).is_some());
    assert_eq!(life_of(&engine, p1), 15);
    assert_eq!(life_of(&engine, p0), 20);
}
