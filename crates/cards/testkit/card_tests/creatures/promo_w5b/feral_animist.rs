//! `crates/cards/sets/2006/src/gpt/feral_animist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn feral_animist() -> CardIndex {
    card_index("beebed34-3a9b-4b51-aacb-1e85d76cf326")
}

/// Feral Animist ({1}{R}{G} 2/1 Goblin Shaman):
/// "{3}: This creature gets +X/+0 until end of turn, where X is its power."
#[test]
fn feral_animist_doubles_power_each_activation_until_eot() {
    let mut e = lk::game(SEED, &[feral_animist()], &[], &[], &[]);
    let animist = lk::obj(&e, lk::P0, feral_animist());
    assert_eq!(pt(&e, animist), (2, 1));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 6)]);
    // First activation: 2/1 -> 4/1; second activation: 4/1 -> 8/1.
    lk::use_ability(&mut e, lk::P0, feral_animist(), 0, &[], &[]);
    assert_eq!(pt(&e, animist), (4, 1));

    lk::use_ability(&mut e, lk::P0, feral_animist(), 0, &[], &[]);
    assert_eq!(pt(&e, animist), (8, 1));

    lk::attack(&mut e, &[animist]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 12);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, animist), (2, 1), "power doubling expires at EOT");
}
