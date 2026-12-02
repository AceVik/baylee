//! `sets/2012/src/rtr/annihilating_fire.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn annihilating_fire() -> CardIndex {
    card_index("762f891e-5d88-42b0-8abf-c69f3421011b")
}

/// Annihilating Fire (`762f891e-5d88-42b0-8abf-c69f3421011b`) — {1}{R}{R} Instant:
/// "Annihilating Fire deals 3 damage to any target. If a creature dealt damage this way would die
/// this turn, exile it instead."
#[test]
fn annihilating_fire_exiles_creature_killed_by_its_damage_or_later_same_turn() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::HEARTWOOD_TREEFOLK],
        &[annihilating_fire(), annihilating_fire(), index::SHOCK],
        &[],
    );
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let treefolk = lk::obj(&e, P1, index::HEARTWOOD_TREEFOLK);

    // Lethal 3 damage to 2/2 Bears exiles it instead of putting it into graveyard.
    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut e, P0, annihilating_fire(), &[bears], &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Exile);

    // Nonlethal 3 damage to 3/4 Treefolk, followed by Shock later this turn, also exiles it.
    lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    lk::cast_at(&mut e, P0, annihilating_fire(), &[treefolk], &[]);
    assert_eq!(lk::zone_of(&e, treefolk), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, treefolk), 3);

    lk::cast_at(&mut e, P0, index::SHOCK, &[treefolk], &[]);
    assert_eq!(lk::zone_of(&e, treefolk), Zone::Exile);
}

#[test]
fn annihilating_fire_can_target_a_player() {
    let mut e = lk::game(SEED, &[], &[], &[annihilating_fire()], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut e, P0, annihilating_fire(), &[], &[P1]);
    assert_eq!(lk::life(&e, P1), 17);
}
