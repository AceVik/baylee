//! `sets/2013/src/dgm/weapon_surge.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn weapon_surge() -> CardIndex {
    card_index("2c46bc05-1133-4eaf-8865-eb8a1d880bd9")
}

/// Weapon Surge (`2c46bc05-1133-4eaf-8865-eb8a1d880bd9`) — {R} Instant (Overload {1}{R}):
/// "Target creature you control gets +1/+0 and gains first strike until end of turn." / Overload
/// buffs every creature you control.
#[test]
fn weapon_surge_buffs_one_or_all_controlled_creatures_when_overloaded() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::HILL_GIANT],
        &[weapon_surge(), weapon_surge()],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    // Normal mode ({R}): Bears gets +1/+0 and first strike; Lions does not.
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_modal(&mut e, P0, weapon_surge(), 0, 0, &[bears], &[]);
    let bc = e.state().object(bears).unwrap().characteristics();
    assert_eq!(bc.power, Some(3));
    assert!(bc.keywords.contains(KeywordSet::FIRST_STRIKE));
    assert!(
        !e.state()
            .object(lions)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::FIRST_STRIKE)
    );

    // Next P0 turn, cast Overloaded ({1}{R}): both P0 creatures get +1/+0 and first strike.
    reach_their_main_phase(&mut e, P1);
    reach_their_main_phase(&mut e, P0);
    lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    lk::cast_modal(&mut e, P0, weapon_surge(), 1, 0, &[], &[]);

    for id in [bears, lions] {
        let c = e.state().object(id).unwrap().characteristics();
        assert_eq!(c.power, Some(3));
        assert!(c.keywords.contains(KeywordSet::FIRST_STRIKE));
    }
    let gc = e.state().object(giant).unwrap().characteristics();
    assert_eq!(gc.power, Some(3));
    assert!(!gc.keywords.contains(KeywordSet::FIRST_STRIKE));
}
