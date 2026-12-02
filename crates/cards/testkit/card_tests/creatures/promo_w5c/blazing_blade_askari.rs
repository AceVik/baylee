//! `cards/sets/2006/src/tsp/blazing_blade_askari.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::Color;

fn blazing_blade_askari() -> CardIndex {
    card_index("a298b2aa-02e3-422a-8804-861fd6bb1068")
}

#[test]
fn blazing_blade_askari_flanks_and_becomes_colorless_until_eot() {
    let mut e = lk::game(
        SEED,
        &[blazing_blade_askari()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let askari = lk::obj(&e, lk::P0, blazing_blade_askari());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(
        e.state()
            .object(askari)
            .unwrap()
            .characteristics()
            .colors
            .contains(Color::Red)
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, blazing_blade_askari(), 0);
    lk::settle(&mut e);
    assert!(
        e.state()
            .object(askari)
            .unwrap()
            .characteristics()
            .colors
            .is_empty(),
        "became colorless until end of turn"
    );

    let _ = lk::attack(&mut e, &[askari]);
    lk::block(&mut e, &[(bear, askari)]);
    lk::through_combat(&mut e);
    assert!(on_battlefield(&e, lk::P0, blazing_blade_askari()).is_some());
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    assert!(
        e.state()
            .object(askari)
            .unwrap()
            .characteristics()
            .colors
            .contains(Color::Red),
        "color restored after end of turn"
    );
}
