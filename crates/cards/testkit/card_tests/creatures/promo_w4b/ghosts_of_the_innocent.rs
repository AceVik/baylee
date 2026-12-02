//! `crates/cards/sets/2005/src/rav/ghosts_of_the_innocent.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn ghosts_of_the_innocent() -> CardIndex {
    card_index("9243bd95-5467-490d-9bd2-4d5ce1ebc589")
}

/// Ghosts of the Innocent ({5}{W}{W} 4/5 Spirit):
/// "If a source would deal damage to a permanent or player, it deals half that
/// damage, rounded down, to that permanent or player instead."
#[test]
fn ghosts_of_the_innocent_halves_all_damage_rounded_down() {
    let mut e = lk::game(
        SEED,
        &[ghosts_of_the_innocent(), index::PRODIGAL_SORCERER],
        &[index::GRIZZLY_BEARS],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let ghosts = lk::obj(&e, lk::P0, ghosts_of_the_innocent());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // Noncombat odd damage: Lightning Bolt (3) -> 3/2 = 1 damage to P1 (20 -> 19).
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 19);

    // 1 damage rounds down to 0: Prodigal Sorcerer ping deals 0 to Bears.
    lk::use_ability(&mut e, lk::P0, index::PRODIGAL_SORCERER, 0, &[bears], &[]);
    assert_eq!(lk::damage_on(&e, bears), 0);

    // Combat even damage: 4/5 Ghosts deals 4/2 = 2 damage to P1 (19 -> 17).
    lk::attack(&mut e, &[ghosts]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
}
