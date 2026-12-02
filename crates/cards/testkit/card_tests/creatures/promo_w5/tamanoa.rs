//! `csp/tamanoa.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn tamanoa() -> CardIndex {
    card_index("14440669-ddf0-46ac-b140-13948a8113b8")
}

/// Whenever a noncreature source you control deals damage you gain that much life;
/// damage from creatures does not trigger Tamanoa.
#[test]
fn tamanoa_gains_life_for_noncreature_damage_but_not_creature_damage() {
    let mut e = lk::game(SEED, &[tamanoa()], &[], &[lightning_bolt()], &[]);
    let spirit = lk::obj(&e, lk::P0, tamanoa());

    // Creature combat damage does not trigger Tamanoa.
    let _ = lk::attack(&mut e, &[spirit]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);
    assert_eq!(lk::life(&e, lk::P0), 20);

    // Noncreature Lightning Bolt deals 3 damage -> P0 gains 3 life.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 15);
    assert_eq!(lk::life(&e, lk::P0), 23);
}
