//! Behavioral test for `cards/enchantments/mv_4/proper_burial.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn proper_burial() -> CardIndex {
    card_index("e5bf77c2-a9b2-4366-8412-e263160403c1")
}

#[test]
fn proper_burial_gains_life_equal_to_your_dying_creatures_toughness_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[proper_burial(), earth_elemental()])
        .battlefield(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Opponent's creature dying does not trigger Proper Burial.
    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    bury(&mut engine, &[opp_bears]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 20);

    // Your 4/5 Earth Elemental dying grants life equal to its toughness (5).
    let elemental = on_battlefield(&engine, p0, earth_elemental()).unwrap();
    bury(&mut engine, &[elemental]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        life_of(&engine, p0),
        25,
        "gained 5 life equal to Earth Elemental's toughness"
    );
}
