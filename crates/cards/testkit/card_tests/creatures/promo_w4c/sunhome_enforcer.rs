//! Sunhome Enforcer — {2}{R}{W} — Creature — Giant Soldier (2/4)
//! "Whenever this creature deals combat damage, you gain that much life.
//!  {1}{R}: This creature gets +1/+0 until end of turn."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sunhome_enforcer() -> CardIndex {
    card_index("a4c6f546-ad58-41ba-aadd-724958cd4611")
}

#[test]
fn sunhome_enforcer_gains_life_equal_to_combat_damage_and_pumps_plus_1_0() {
    let mut e = lk::game(44, &[sunhome_enforcer()], &[grizzly_bears()], &[], &[]);
    let enforcer = lk::obj(&e, lk::P0, sunhome_enforcer());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 1)],
    );
    lk::use_ability(&mut e, lk::P0, sunhome_enforcer(), 1, &[], &[]);
    assert_eq!(pt(&e, enforcer), (3, 4));

    let _ = lk::attack(&mut e, &[enforcer]);
    lk::block(&mut e, &[(bears, enforcer)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P0), 23);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, enforcer), (2, 4));
}
