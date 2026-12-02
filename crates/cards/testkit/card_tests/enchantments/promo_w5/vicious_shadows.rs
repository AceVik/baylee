//! Tests for `Vicious Shadows` (`9707ac4f-6493-47fe-9c31-4daf469b5c6e`).
use super::*;

fn vicious_shadows() -> CardIndex {
    card_index("9707ac4f-6493-47fe-9c31-4daf469b5c6e")
}

#[test]
fn vicious_shadows_deals_damage_equal_to_target_hand_size_when_creature_dies() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(558, swamp())
        .battlefield(0, &[vicious_shadows(), swamp(), forest(), forest()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[putrefy()])
        .hand(1, &[forest(), island(), swamp(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p0, putrefy());
    aim_at(&mut engine, p0, bears);

    w5_aim_player(&mut engine, p0, p1);
    w5_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 16);
}
