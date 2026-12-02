//! Behavioral test for `cards/enchantments/auras/mv_3/fatal_attraction.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fatal_attraction() -> CardIndex {
    card_index("e5d896f0-78ed-4374-bca0-9b1a70cab86c")
}

#[test]
fn fatal_attraction_deals_two_on_entry_and_four_on_your_upkeep() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .hand(0, &[fatal_attraction()])
        .battlefield(1, &[serra_angel()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    cast_aura_on(&mut engine, p0, fatal_attraction(), angel);

    // 4/4 Serra Angel took 2 damage on ETB, surviving cleanly.
    assert!(on_battlefield(&engine, p1, serra_angel()).is_some());
    assert_eq!(engine.state().object(angel).unwrap().damage, 2);

    // P1's turn resets damage; P0's next upkeep deals 4 damage -> kills 4/4 Serra Angel.
    next_turn_main(&mut engine, p1);
    next_turn_main(&mut engine, p0);
    assert!(
        in_graveyard(&engine, p1, serra_angel()).is_some(),
        "4 damage on controller's upkeep destroys enchanted 4/4"
    );
    assert!(in_graveyard(&engine, p0, fatal_attraction()).is_some());
}
