//! `cards/sets/2008/src/eve/ballynock_trapper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn ballynock_trapper() -> CardIndex {
    card_index("96232342-3ec7-4740-a114-969537b8f2fc")
}

#[test]
fn ballynock_trapper_taps_creature_and_untaps_on_white_spell() {
    let mut e = lk::game(
        SEED,
        &[ballynock_trapper()],
        &[serra_angel(), grizzly_bears()],
        &[index::SAVANNAH_LIONS],
        &[],
    );
    let trapper = lk::obj(&e, lk::P0, ballynock_trapper());
    let angel = lk::obj(&e, lk::P1, serra_angel());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    lk::use_ability(&mut e, lk::P0, ballynock_trapper(), 0, &[angel], &[]);
    assert!(lk::tapped(&e, trapper));
    assert!(lk::tapped(&e, angel));

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, lk::P0, index::SAVANNAH_LIONS);
    lk::settle(&mut e);
    assert!(!lk::tapped(&e, trapper), "untapped when white spell cast");

    lk::use_ability(&mut e, lk::P0, ballynock_trapper(), 0, &[bear], &[]);
    assert!(lk::tapped(&e, bear));
}
