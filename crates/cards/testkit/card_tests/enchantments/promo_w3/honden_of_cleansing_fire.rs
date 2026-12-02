//! `cards/2004/src/chk/honden_of_cleansing_fire.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn honden_of_cleansing_fire() -> CardIndex {
    card_index("15ee7e1d-b13e-4fd0-bc41-345b6ed34f53")
}

fn honden_of_seeing_winds() -> CardIndex {
    card_index("45beca46-480c-4771-ba46-78b6ac7d5c2c")
}

/// `Honden of Cleansing Fire` ({3}{W}, Legendary Shrine):
/// Gains 2 life for each Shrine you control at the beginning of your upkeep,
/// ignoring opponent's Shrines.
#[test]
fn honden_of_cleansing_fire_gains_two_life_per_controlled_shrine_on_upkeep() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[honden_of_cleansing_fire(), honden_of_seeing_winds()])
        .battlefield(1, &[honden_of_cleansing_fire()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Two controlled Shrines (+4 life, ignoring P1's Shrine); Seeing Winds drew 2.
    assert_eq!(life_of(&engine, p0), 24);
    assert_eq!(life_of(&engine, PlayerId::new(1)), 20);
}
