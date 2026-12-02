//! `cards/sets/2015/src/dtk/sarkhan_unbroken.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn sarkhan_unbroken() -> CardIndex {
    card_index("1d37b453-f10c-42f2-8390-626a8a8eb27c")
}

#[test]
fn sarkhan_unbroken_draws_makes_any_mana_spawns_dragon_and_tutors_dragons() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(7_260, forest())
        .battlefield(0, &[sarkhan_unbroken()])
        .hand(0, &[volcanic_dragon(), serra_angel()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sarkhan = on_battlefield(&engine, p0, sarkhan_unbroken()).expect("Sarkhan deployed");

    // +1 draws a card and adds one mana of any color.
    let lib_before = library_size(&engine, p0);
    activate(&mut engine, p0, sarkhan_unbroken(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseColor, got {:?}", engine.pending());
    };
    assert!(options.contains(&ManaColor::Black));
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Black))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, sarkhan, CounterKind::Loyalty), 5);
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Black),
        1
    );

    // -2 creates a 4/4 red Dragon creature token with flying.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, sarkhan_unbroken(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, sarkhan, CounterKind::Loyalty), 3);
    let dragon = tokens_of(&engine, p0)[0];
    assert_eq!(pt(&engine, dragon), (4, 4));
    assert!(keywords(&engine, dragon).contains(KeywordSet::FLYING));
    let d_chars = engine.state().object(dragon).unwrap().characteristics();
    assert!(d_chars.colors.contains(baylee_core::color::Color::Red));
    assert!(
        d_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::DRAGON)
    );

    // -8 searches library for any number of Dragon creature cards (not Angel) onto battlefield.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, sarkhan, 5);
    let lib_dragon = hand_to_library_top(&mut engine, p0, volcanic_dragon());
    let lib_angel = hand_to_library_top(&mut engine, p0, serra_angel());
    activate(&mut engine, p0, sarkhan_unbroken(), 2);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected SearchLibrary, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![lib_dragon]);
    assert!(!options.contains(&lib_angel));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![lib_dragon],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, volcanic_dragon()).is_some());
    assert!(on_battlefield(&engine, p0, serra_angel()).is_none());
}
