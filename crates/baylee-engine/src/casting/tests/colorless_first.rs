//! Child of `casting::tests`: `HouseRules::colorless_pays_generic_first`,
//! as the payer every spell and ability pays through reads it.
#[allow(clippy::wildcard_imports)]
use super::*;

/// Seat 0's pool after paying `cost` out of `colorless` colorless and
/// `green` green, with the rule `on` or off, as (green, colorless) left.
fn left_after(on: bool, colorless: u32, green: u32, cost: &str) -> (u32, u32) {
    let mut state = state();
    state.colorless_pays_generic_first = on;
    state.players[0]
        .mana_pool
        .add(ManaColor::Colorless, colorless);
    state.players[0].mana_pool.add(ManaColor::Green, green);
    assert!(pay_mana_for(&mut state, me(), SpendFor::Other, &ManaCost::parse(cost)).is_some());
    let pool = &state.players[0].mana_pool;
    (
        pool.available(ManaColor::Green),
        pool.available(ManaColor::Colorless),
    )
}

/// Under the rule a generic cost takes the colorless mana and leaves the
/// green; a green pip still takes green, and a generic cost bigger than the
/// colorless takes the rest in green. Without the rule the generic part
/// takes green before colorless, exactly as it always has.
#[test]
fn a_generic_cost_takes_colorless_mana_first_under_the_rule_and_only_there() {
    assert_eq!(left_after(true, 1, 1, "{1}"), (1, 0));
    assert_eq!(left_after(false, 1, 1, "{1}"), (0, 1));
    assert_eq!(left_after(true, 2, 2, "{2}{G}"), (1, 0));
    assert_eq!(left_after(false, 2, 2, "{2}{G}"), (0, 1));
    assert_eq!(left_after(true, 1, 3, "{3}"), (1, 0));
    assert_eq!(left_after(true, 2, 1, "{C}{1}"), (1, 0));
    assert_eq!(left_after(false, 2, 1, "{C}{1}"), (0, 1));
}

/// Where colorless mana may pay a colored symbol (Mycosynth Lattice), it is
/// the one mana that pays everything, so the rule asks nothing of the
/// payment and the old order, colorless last, keeps it.
#[test]
fn colorless_mana_that_pays_colors_is_not_preferred() {
    let mut state = state();
    state.colorless_pays_generic_first = true;
    let mut pool = ManaPool::new();
    pool.add(ManaColor::Colorless, 2);
    pool.add(ManaColor::Green, 1);
    assert_eq!(
        colorless_first(&state, &pool, ManaSpending::EXACT, [0; 6]),
        [0, 0, 0, 0, 0, 2]
    );
    assert_eq!(
        colorless_first(&state, &pool, ManaSpending::ANY_COLOR, [0; 6]),
        [0; 6]
    );
    assert_eq!(
        colorless_first(&state, &pool, ManaSpending::EXACT, [0, 0, 0, 0, 1, 3]),
        [0, 0, 0, 0, 1, 3],
        "a stronger preference stays"
    );
    state.colorless_pays_generic_first = false;
    assert_eq!(
        colorless_first(&state, &pool, ManaSpending::EXACT, [0, 0, 0, 0, 1, 0]),
        [0, 0, 0, 0, 1, 0]
    );
}
