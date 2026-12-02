//! Tests for `Eel Umbra` (`4be1ecd0-ee41-4ac0-9155-0fcae7a4d337`).
use super::*;

fn eel_umbra() -> CardIndex {
    card_index("4be1ecd0-ee41-4ac0-9155-0fcae7a4d337")
}

#[test]
fn eel_umbra_has_flash_buffs_one_one_and_protects_with_umbra_armor() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(614, island())
        .battlefield(0, &[island(), island(), llanowar_elves()])
        .battlefield(1, &[mountain()])
        .hand(0, &[eel_umbra()])
        .hand(1, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    cast_from_hand(&mut engine, p1, shock());
    aim_at(&mut engine, p1, elves);

    // P0 flashes Eel Umbra in response so Elves survives as 2/2.
    cast_from_hand(&mut engine, p0, eel_umbra());
    aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, elves), (2, 2));
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());
}
