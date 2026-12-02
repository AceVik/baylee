//! `crates/cards/sets/2006/src/gpt/rabble_rouser.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn rabble_rouser() -> CardIndex {
    card_index("1d591c00-7086-4337-bdb8-a5f35568f04e")
}

/// Rabble-Rouser ({3}{R} 1/1 Goblin Shaman):
/// "Bloodthirst 1."
/// "{R}, {T}: Attacking creatures get +X/+0 until end of turn, where X is this
/// creature's power."
#[test]
fn rabble_rouser_bloodthirst_1_pumps_attacking_creatures_by_its_power() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[],
        &[index::LIGHTNING_BOLT, rabble_rouser()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);

    // Damage P1 -> Bloodthirst 1 makes Rabble-Rouser a 2/2.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 3)],
    );
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P1]);
    lk::cast_at(&mut e, lk::P0, rabble_rouser(), &[], &[]);
    let rouser = lk::obj(&e, lk::P0, rabble_rouser());
    assert_eq!(pt(&e, rouser), (2, 2));

    // Next turn: attack with Grizzly Bears only; activate Rabble-Rouser before combat damage.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[]);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::use_ability(&mut e, lk::P0, rabble_rouser(), 0, &[], &[]);
    assert_eq!(pt(&e, bears), (4, 2), "attacking Bears got +2/+0");
    assert_eq!(pt(&e, lions), (2, 1), "non-attacking Lions unaffected");

    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 13, "17 - 4 = 13");

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, bears), (2, 2));
}
