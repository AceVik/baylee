//! `cards/sets/2011/src/m12/garruk_primal_hunter.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn garruk_primal_hunter() -> CardIndex {
    card_index("298a7e1a-b254-442e-bc1d-2a3e5296d849")
}

#[test]
fn garruk_primal_hunter_makes_beast_draws_by_greatest_power_and_creates_wurms_per_land() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(7_110, forest())
        .battlefield(
            0,
            &[
                garruk_primal_hunter(),
                llanowar_elves(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let garruk = on_battlefield(&engine, p0, garruk_primal_hunter()).expect("Garruk deployed");

    // +1 creates a 3/3 green Beast token.
    activate(&mut engine, p0, garruk_primal_hunter(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, garruk, CounterKind::Loyalty), 4);
    let beasts = tokens_of(&engine, p0);
    assert_eq!(beasts.len(), 1);
    assert_eq!(pt(&engine, beasts[0]), (3, 3));
    let b_chars = engine.state().object(beasts[0]).unwrap().characteristics();
    assert!(b_chars.colors.contains(baylee_core::color::Color::Green));
    assert!(
        b_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::BEAST)
    );

    // -3 draws cards equal to greatest power among creatures you control (3 from Beast).
    cross_into_the_next_own_main(&mut engine, p0);
    let lib_before = library_size(&engine, p0);
    activate(&mut engine, p0, garruk_primal_hunter(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, garruk, CounterKind::Loyalty), 1);
    assert_eq!(library_size(&engine, p0), lib_before - 3);

    // -6 creates a 6/6 green Wurm token for each land you control (3 lands -> 3 Wurms).
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, garruk, 5);
    activate(&mut engine, p0, garruk_primal_hunter(), 2);
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 4);
    let wurms: Vec<ObjectId> = tokens
        .into_iter()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .unwrap()
                .characteristics()
                .subtypes
                .contains(baylee_core::generated::subtypes::creature::WURM)
        })
        .collect();
    assert_eq!(wurms.len(), 3);
    assert_eq!(pt(&engine, wurms[0]), (6, 6));
    assert!(
        engine
            .state()
            .object(wurms[0])
            .unwrap()
            .characteristics()
            .colors
            .contains(baylee_core::color::Color::Green)
    );
}
