//! `cards/sets/2008/src/eve/cinder_pyromancer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn cinder_pyromancer() -> CardIndex {
    card_index("47bfee3e-34b4-4b89-aaf8-f74e0c3d3c62")
}

#[test]
fn cinder_pyromancer_pings_opponent_and_untaps_on_red_spell() {
    let mut e = lk::game(
        SEED,
        &[cinder_pyromancer()],
        &[],
        &[index::RAGING_GOBLIN],
        &[],
    );
    let pyro = lk::obj(&e, lk::P0, cinder_pyromancer());

    lk::use_ability(&mut e, lk::P0, cinder_pyromancer(), 0, &[], &[lk::P1]);
    assert!(lk::tapped(&e, pyro));
    assert_eq!(lk::life(&e, lk::P1), 19);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, index::RAGING_GOBLIN);
    lk::settle(&mut e);
    assert!(!lk::tapped(&e, pyro));

    lk::use_ability(&mut e, lk::P0, cinder_pyromancer(), 0, &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 18);
}
