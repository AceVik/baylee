//! `cards/creatures/promo_w1a/benevolent_unicorn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn benevolent_unicorn() -> CardIndex {
    card_index("b437c963-def5-40d6-b567-ae9f1d2a0fa5")
}

/// Benevolent Unicorn ({1}{W} 1/2 Unicorn):
/// "If a spell would deal damage to a permanent or player, it deals that much
/// damage minus 1 to that permanent or player instead."
#[test]
fn benevolent_unicorn_reduces_spell_damage_only() {
    let mut e = lk::game(
        SEED,
        &[benevolent_unicorn(), grizzly_bears(), prodigal_sorcerer()],
        &[craw_wurm()],
        &[lightning_bolt(), lightning_bolt()],
        &[],
    );
    let wurm = lk::obj(&e, lk::P1, craw_wurm());
    let bears = lk::obj(&e, lk::P0, grizzly_bears());

    // Spell damage to a player: 3 - 1 = 2.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 18);

    // Spell damage to a permanent: 3 - 1 = 2.
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[wurm], &[]);
    assert_eq!(lk::damage_on(&e, wurm), 2);

    // Activated ability damage is NOT from a spell: full 1 damage.
    lk::use_ability(&mut e, lk::P0, prodigal_sorcerer(), 0, &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 17);

    // Combat damage is NOT from a spell: full 2 damage.
    let _ = lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);
}
