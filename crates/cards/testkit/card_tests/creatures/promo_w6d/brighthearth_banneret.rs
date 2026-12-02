//! Behavioral tests for Brighthearth Banneret.

#[allow(clippy::wildcard_imports)]
use super::*;

fn brighthearth_banneret() -> CardIndex {
    card_index("04120095-74a5-4284-bfba-aeb0b509dc84")
}

fn hatchet_bully() -> CardIndex {
    card_index("860affd6-8f48-4630-b613-d147299b0355")
}

#[test]
fn brighthearth_banneret_reduces_elemental_and_warrior_spells() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[brighthearth_banneret(), mountain(), forest(), forest()],
        )
        .hand(0, &[hatchet_bully(), giant_growth()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bully = in_hand(&engine, p0, hatchet_bully()).expect("goblin warrior in hand");
    tap_all_mana(&mut engine, p0);
    assert!(priority_offer(&engine).castable.contains(&bully));

    cast_with_floating(&mut engine, p0, hatchet_bully());
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, hatchet_bully()).is_some());
}

#[test]
fn brighthearth_banneret_reinforce_discards_from_hand_and_adds_counter() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[gray_ogre(), mountain(), forest()])
        .hand(0, &[brighthearth_banneret()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre on board");
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, brighthearth_banneret(), 0);
    aim_at(&mut engine, p0, ogre);

    assert!(in_graveyard(&engine, p0, brighthearth_banneret()).is_some());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, ogre, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, ogre), (3, 3));
}
