//! `cards/sets/2008/src/ala/sphinx_sovereign.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sphinx_sovereign() -> CardIndex {
    card_index("41907508-9ffc-4e01-969a-4f9c35cdf548")
}

#[test]
fn sphinx_sovereign_gains_three_when_untapped_or_drains_opponents_when_tapped() {
    let mut e = lk::game(SEED, &[sphinx_sovereign()], &[], &[], &[]);
    let sphinx = lk::obj(&e, lk::P0, sphinx_sovereign());
    assert!(keywords(&e, sphinx).contains(KeywordSet::FLYING));

    // P0 end step untapped -> P0 gains 3 life.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::life(&e, lk::P0), 23);
    assert_eq!(lk::life(&e, lk::P1), 20);

    // Next P0 turn: attack with Sphinx (becomes tapped, deals 6), end step drains 3.
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[sphinx]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, sphinx));
    assert_eq!(lk::life(&e, lk::P1), 14);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::life(&e, lk::P0), 23);
    assert_eq!(
        lk::life(&e, lk::P1),
        11,
        "tapped at end step drained 3 life"
    );
}
