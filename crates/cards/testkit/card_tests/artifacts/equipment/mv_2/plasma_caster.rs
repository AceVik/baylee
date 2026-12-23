//! Plasma Caster: the blocker is exiled or burned, by a coin.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1c50c637-750c-4e31-a69c-915430fc3194")
}

/// Two seeds of coins between them show both sides; the creature that blocks
/// somebody else is never a target.
#[test]
fn a_coin_decides_over_the_blocker() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut seen = [false; 2];
    for seed in 0..12 {
        let theirs = [giant, index::WALL_OF_STONE];
        let mut e = kit::game_now(seed, &[card(), bears, giant], &theirs, &[], &[]);
        let (wearer, other) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, giant));
        let [blocker, wall] = theirs.map(|c| kit::obj(&e, P1, c));
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
        kit::use_ability(&mut e, P0, card(), 0, &[wearer], &[]);
        kit::attack(&mut e, &[wearer, other]);
        kit::block(&mut e, &[(blocker, wearer), (wall, other)]);
        activate(&mut e, P0, card(), 3);
        if let Pending::ChooseTargets { options, .. } = e.pending().clone() {
            assert_eq!(options, vec![blocker]);
            kit::aim(&mut e, &[blocker], &[]);
        }
        kit::settle(&mut e);
        let exiled = kit::zone_of(&e, blocker) == Zone::Exile;
        assert!(exiled || kit::damage_on(&e, blocker) == 1);
        seen[usize::from(exiled)] = true;
    }
    assert_eq!(seen, [true, true], "twelve coins show both sides");
}
