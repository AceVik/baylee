//! `sets/2012/src/rtr/essence_backlash.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn essence_backlash() -> CardIndex {
    card_index("f51ed0b4-c144-458e-b97c-618b9e1cf25d")
}

/// Essence Backlash (`f51ed0b4-c144-458e-b97c-618b9e1cf25d`) — {2}{U}{R} Instant:
/// "Counter target creature spell. Essence Backlash deals damage equal to that spell's power
/// to its controller."
#[test]
fn essence_backlash_counters_creature_spell_and_deals_its_power_to_controller() {
    let mut e = lk::game(SEED, &[], &[], &[essence_backlash()], &[index::CRAW_WURM]);
    reach_their_main_phase(&mut e, P1);

    lk::float(&mut e, P1, &[(ManaColor::Green, 6)]);
    lk::announce(&mut e, P1, index::CRAW_WURM, 0, 0, &[], &[]);
    let wurm = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();
    lk::pass_once(&mut e);

    lk::float(&mut e, P0, &[(ManaColor::Blue, 3), (ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P0, essence_backlash(), &[wurm], &[]);

    assert_eq!(
        lk::zone_of(&e, wurm),
        Zone::Graveyard,
        "creature spell countered"
    );
    assert_eq!(
        lk::life(&e, P1),
        14,
        "deals 6 damage equal to Craw Wurm's power"
    );
}

#[test]
fn essence_backlash_cannot_target_noncreature_spell() {
    let mut e = lk::game(SEED, &[], &[], &[essence_backlash()], &[index::OPT]);
    reach_their_main_phase(&mut e, P1);

    lk::float(&mut e, P1, &[(ManaColor::Blue, 1)]);
    lk::announce(&mut e, P1, index::OPT, 0, 0, &[], &[]);
    lk::pass_once(&mut e);

    lk::float(&mut e, P0, &[(ManaColor::Blue, 3), (ManaColor::Red, 1)]);
    assert!(!lk::castable(&e, P0, essence_backlash()));
}
