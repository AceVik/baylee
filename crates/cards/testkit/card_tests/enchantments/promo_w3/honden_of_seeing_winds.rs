//! `cards/2004/src/chk/honden_of_seeing_winds.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn honden_of_seeing_winds() -> CardIndex {
    card_index("45beca46-480c-4771-ba46-78b6ac7d5c2c")
}

fn honden_of_cleansing_fire() -> CardIndex {
    card_index("15ee7e1d-b13e-4fd0-bc41-345b6ed34f53")
}

/// `Honden of Seeing Winds` ({4}{U}, Legendary Shrine):
/// Draws one card per Shrine you control at the beginning of your upkeep,
/// ignoring opponent's Shrines.
#[test]
fn honden_of_seeing_winds_draws_per_controlled_shrine_on_upkeep() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[honden_of_seeing_winds(), honden_of_cleansing_fire()])
        .battlefield(1, &[honden_of_seeing_winds()])
        .start();
    keep_mulligans(&mut engine);

    let lib0 = library_size(&engine, p0);
    let lib1 = library_size(&engine, p1);
    reach_main_phase(&mut engine, p0);
    assert_eq!(library_size(&engine, p0), lib0 - 2);
    assert_eq!(library_size(&engine, p1), lib1);
}
