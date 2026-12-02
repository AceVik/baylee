//! `cards/artifacts/.../sphere_of_the_suns.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sphere_of_the_suns() -> CardIndex {
    card_index("7c709413-dacf-48af-8ac9-8f61b2699bf1")
}

/// Enters tapped with 3 charge counters; `{T}`, Remove a charge counter adds
/// one mana of any color until the counters are spent.
#[test]
fn sphere_of_the_suns_enters_tapped_with_three_charges_and_makes_any_color() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains()])
        .hand(0, &[sphere_of_the_suns()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, sphere_of_the_suns());
    pass_until(&mut engine, stack_is_empty);

    let sphere = on_battlefield(&engine, p0, sphere_of_the_suns()).expect("Sphere on board");
    assert!(is_tapped(&engine, sphere));
    assert_eq!(counters_on(&engine, sphere, CounterKind::Charge), 3);

    // Spend all 3 charge counters across three turns -> ability no longer offered at 0 charges.
    for (idx, color) in [ManaColor::Blue, ManaColor::Black, ManaColor::Green]
        .into_iter()
        .enumerate()
    {
        assert!(walk_to_own_main(&mut engine, p1));
        assert!(walk_to_own_main(&mut engine, p0));
        activate(&mut engine, p0, sphere_of_the_suns(), 0);
        engine.apply(p0, PlayerAction::ChooseColor(color)).unwrap();
        assert_eq!(engine.state().players[0].mana_pool.available(color), 1);
        assert_eq!(
            usize::from(counters_on(&engine, sphere, CounterKind::Charge)),
            2 - idx
        );
    }

    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    assert!(!ability_offered(&engine, sphere, 0));
}
