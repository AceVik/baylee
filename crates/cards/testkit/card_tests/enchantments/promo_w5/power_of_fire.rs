//! Tests for `Power of Fire` (`df4903cb-50fa-4620-8470-6a6a398fc1ef`).
use super::*;

fn power_of_fire() -> CardIndex {
    card_index("df4903cb-50fa-4620-8470-6a6a398fc1ef")
}

#[test]
fn power_of_fire_grants_ping_to_enchanted_creature() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(538, mountain())
        .battlefield(0, &[mountain(), mountain(), grizzly_bears()])
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[power_of_fire()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elf = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    w5_cast_aura(&mut engine, p0, power_of_fire(), bears);

    w5_activate_granted(&mut engine, p0, bears);
    w5_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 19);

    w5_advance_to_turn_main(&mut engine, 3, p0);
    w5_activate_granted(&mut engine, p0, bears);
    aim_at(&mut engine, p0, elf);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
}
