//! Auras sacrificed for what they do to the creature they enchanted, which
//! they still know (CR 608.2h).

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use lk::{P0, P1};

/// Phantom Wings (MMQ #93): "Enchanted creature has flying. Sacrifice this Aura:
/// Return enchanted creature to its owner's hand." Below rules revision 6 the
/// second ability was missing.
#[test]
fn phantom_wings_carries_its_creature_home() {
    let wings = index::PHANTOM_WINGS;
    for revision in [5, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[gray_ogre()], &[wings], &[]);
        let ogre = lk::obj(&e, P1, gray_ogre());
        lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
        lk::cast_at(&mut e, P0, wings, &[ogre], &[]);
        let aura = lk::obj(&e, P0, wings);
        assert!(keywords(&e, ogre).contains(KeywordSet::FLYING));
        assert_eq!(lk::offered(&e, wings, P0, 0), revision > 5);
        if revision > 5 {
            lk::use_ability(&mut e, P0, wings, 0, &[], &[]);
            assert_eq!(lk::zone_of(&e, aura), Zone::Graveyard);
            assert_eq!(lk::zone_of(&e, ogre), Zone::Hand);
            assert!(in_hand(&e, P1, gray_ogre()).is_some());
        }
    }
}

/// Path to Redemption (TLA #31): "Enchanted creature can't attack or block. {5},
/// Sacrifice this Aura: Exile enchanted creature. Create a 1/1 white Ally
/// creature token. Activate only during your turn." Below rules revision 6 it
/// was a stub.
#[test]
fn path_to_redemption_trades_its_creature_for_an_ally() {
    let path = index::PATH_TO_REDEMPTION;
    let mut e = lk::game_now(SEED, &[], &[gray_ogre()], &[path], &[]);
    let ogre = lk::obj(&e, P1, gray_ogre());
    lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut e, P0, path, &[ogre], &[]);
    pass_until(&mut e, |e| lk::in_own_main(e, P1));
    lk::pass_once(&mut e);
    lk::float(&mut e, P0, &[(ManaColor::White, 5)]);
    assert!(!lk::offered(&e, path, P0, 0), "not in their turn");
    lk::next_main(&mut e, P0);
    lk::float(&mut e, P0, &[(ManaColor::White, 5)]);
    lk::use_ability(&mut e, P0, path, 0, &[], &[]);
    assert_eq!(lk::zone_of(&e, ogre), Zone::Exile);
    let battlefield = e.state().zones.list(ZoneLocation::Battlefield).clone();
    let [ally] = battlefield[..] else {
        panic!("the Ally alone, got {battlefield:?}");
    };
    assert_eq!(pt(&e, ally), (1, 1));
    assert_eq!(e.state().object(ally).unwrap().controller, P0);
}
