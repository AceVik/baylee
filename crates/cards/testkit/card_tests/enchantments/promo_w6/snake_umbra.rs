//! Tests for `Snake Umbra` (`70ed2052-f03c-461d-b32a-8835c97c559f`).
use super::*;

fn snake_umbra() -> CardIndex {
    card_index("70ed2052-f03c-461d-b32a-8835c97c559f")
}

#[test]
fn snake_umbra_draws_on_opponent_damage_and_has_umbra_armor() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(643, forest())
        .battlefield(0, &[forest(), forest(), forest(), prodigal_sorcerer()])
        .battlefield(1, &[swamp(), forest(), forest()])
        .hand(0, &[snake_umbra()])
        .hand(1, &[putrefy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tim = on_battlefield(&engine, p0, prodigal_sorcerer()).unwrap();
    w6_cast_aura(&mut engine, p0, snake_umbra(), tim);
    assert_eq!(pt(&engine, tim), (2, 2));

    let hand_before = w6_hand_count(&engine, p0);
    activate(&mut engine, p0, prodigal_sorcerer(), 0);
    w6_aim_player(&mut engine, p0, p1);
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 19);
    assert_eq!(w6_hand_count(&engine, p0), hand_before + 1);

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, putrefy());
    aim_at(&mut engine, p1, tim);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, prodigal_sorcerer()).is_some());
    assert!(in_graveyard(&engine, p0, snake_umbra()).is_some());
}
