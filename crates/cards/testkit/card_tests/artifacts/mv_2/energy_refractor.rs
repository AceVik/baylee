//! `cards/artifacts/mv_2/energy_refractor.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::preset::HouseRules;

// oracle_id = "fd9dde4c-bacd-48d8-b4c9-a6a04f0b3338"
fn energy_refractor() -> CardIndex {
    card_index("fd9dde4c-bacd-48d8-b4c9-a6a04f0b3338")
}

/// What is left in seat 0's pool after Sol Ring and a Forest are tapped and
/// Energy Refractor's "{2}: Add one mana of any color." is activated for
/// red, as (green, colorless, red).
fn refract_for_red(rules: HouseRules) -> (u32, u32, u32) {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(234, forest())
        .battlefield(0, &[sol_ring(), forest(), energy_refractor()])
        .house_rules(rules)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    let refractor = on_battlefield(&engine, p0, energy_refractor()).expect("the Refractor stands");
    assert_eq!(
        tap_mana_where(&mut engine, p0, |id| id != refractor),
        2,
        "Sol Ring and the Forest"
    );
    let pool = &engine.state().players[0].mana_pool;
    assert_eq!(
        (
            pool.available(ManaColor::Green),
            pool.available(ManaColor::Colorless)
        ),
        (1, 2)
    );

    activate(&mut engine, p0, energy_refractor(), 1);
    let Pending::ChooseColor { player, .. } = engine.pending().clone() else {
        panic!("expected a colour choice, got {:?}", engine.pending())
    };
    assert_eq!(player, p0);
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    let pool = &engine.state().players[0].mana_pool;
    assert_eq!(pool.total(), 2, "two paid, one made, of three");
    (
        pool.available(ManaColor::Green),
        pool.available(ManaColor::Colorless),
        pool.available(ManaColor::Red),
    )
}

/// Energy Refractor turns two mana into one of any color. Paid from Sol
/// Ring's two colorless and a Forest's green, at a table it takes the two
/// colorless and leaves the green (`HouseRules::colorless_pays_generic_first`,
/// report 01a23ea4): the player filtered colorless into red and still has
/// their green.
///
/// A training game and every record from before the rule pay as they always
/// did: the generic cost takes the green first and leaves one colorless.
#[test]
fn energy_refractor_is_paid_with_colorless_mana_first_at_a_table() {
    // A new table's rule, on the loop policy this engine runs.
    let table = HouseRules {
        loop_policy: HouseRules::default().loop_policy,
        ..HouseRules::new_table()
    };
    assert!(table.colorless_pays_generic_first);
    assert_eq!(refract_for_red(table), (1, 0, 1));
    assert_eq!(refract_for_red(HouseRules::default()), (0, 1, 1));
    assert_eq!(refract_for_red(HouseRules::for_a_table()), (0, 1, 1));
}
