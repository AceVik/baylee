//! `cards/instants/promo_w1b/shade_s_breath.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn shade_s_breath() -> CardIndex {
    card_index("6b4a4de7-ec26-45ab-a460-e6c005000bf0")
}

#[test]
fn shade_s_breath_makes_own_creatures_black_shades_with_pump_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears(), index::SAVANNAH_LIONS],
        &[grizzly_bears()],
        &[shade_s_breath()],
        &[],
    );
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let my_lions = lk::obj(&engine, lk::P0, index::SAVANNAH_LIONS);
    let their_bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut engine, lk::P0, shade_s_breath());
    lk::settle(&mut engine);

    for own in [my_bears, my_lions] {
        assert_eq!(
            engine.state().object(own).unwrap().characteristics().colors,
            baylee_core::color::ColorSet::of(baylee_core::color::Color::Black)
        );
        assert!(kit::has_subtype(
            &engine,
            own,
            baylee_core::generated::subtypes::creature::SHADE
        ));
    }
    assert!(!kit::has_subtype(
        &engine,
        my_bears,
        baylee_core::generated::subtypes::creature::BEAR
    ));
    assert!(!kit::has_subtype(
        &engine,
        my_lions,
        baylee_core::generated::subtypes::creature::CAT
    ));
    assert!(!kit::has_subtype(
        &engine,
        their_bears,
        baylee_core::generated::subtypes::creature::SHADE
    ));
    assert_eq!(
        engine
            .state()
            .object(their_bears)
            .unwrap()
            .characteristics()
            .colors,
        baylee_core::color::ColorSet::of(baylee_core::color::Color::Green)
    );

    // Activate granted "{B}: This creature gets +1/+1 until end of turn." twice on Grizzly Bears.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 2)]);
    let pump_ab = kit::offered(&engine, my_bears)[0];
    kit::activate_object(&mut engine, lk::P0, my_bears, pump_ab);
    lk::settle(&mut engine);
    kit::activate_object(&mut engine, lk::P0, my_bears, pump_ab);
    lk::settle(&mut engine);
    assert_eq!(pt(&engine, my_bears), (4, 4));
    assert_eq!(pt(&engine, my_lions), (2, 1));

    // Wears off at cleanup.
    kit::walk_to_next_own_main(&mut engine, lk::P0);
    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 1)]);
    assert_eq!(pt(&engine, my_bears), (2, 2));
    assert!(kit::has_subtype(
        &engine,
        my_bears,
        baylee_core::generated::subtypes::creature::BEAR
    ));
    assert!(!kit::has_subtype(
        &engine,
        my_bears,
        baylee_core::generated::subtypes::creature::SHADE
    ));
    assert!(kit::offered(&engine, my_bears).is_empty());
}
