//! `crates/cards/sets/2006/src/dis/wakestone_gargoyle.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn wakestone_gargoyle() -> CardIndex {
    card_index("11284767-7095-4e0e-bc60-c69d58098348")
}

/// Wakestone Gargoyle ({3}{W} 3/4 Gargoyle):
/// "Defender, flying."
/// "{1}{W}: Creatures you control with defender can attack this turn as though
/// they didn't have defender."
#[test]
fn wakestone_gargoyle_lets_your_defenders_attack_until_eot() {
    // Without activating: neither defender can attack.
    let mut e_idle = lk::game(
        SEED,
        &[wakestone_gargoyle(), index::WALL_OF_AIR],
        &[],
        &[],
        &[],
    );
    let idle_gargoyle = lk::obj(&e_idle, lk::P0, wakestone_gargoyle());
    let idle_wall = lk::obj(&e_idle, lk::P0, index::WALL_OF_AIR);
    let idle_attackers = lk::attackers_offered(&mut e_idle);
    assert!(!idle_attackers.contains(&idle_gargoyle));
    assert!(!idle_attackers.contains(&idle_wall));

    // After activating {1}{W}: both defenders can attack and fly over ground Bears.
    let mut e = lk::game(
        SEED + 1,
        &[wakestone_gargoyle(), index::WALL_OF_AIR],
        &[index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let gargoyle = lk::obj(&e, lk::P0, wakestone_gargoyle());
    let wall = lk::obj(&e, lk::P0, index::WALL_OF_AIR);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    lk::use_ability(&mut e, lk::P0, wakestone_gargoyle(), 0, &[], &[]);

    let offer = lk::attack(&mut e, &[gargoyle, wall]);
    assert!(!lk::may_block(&offer, bears, gargoyle));
    assert!(!lk::may_block(&offer, bears, wall));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16, "3 + 1 = 4 flying damage");

    // Effect wears off next turn: neither defender can attack again.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let next_attackers = lk::attackers_offered(&mut e);
    assert!(!next_attackers.contains(&gargoyle));
    assert!(!next_attackers.contains(&wall));
}
