//! Vivien's Invocation, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// With Winding Constrictor out, how a creature enters is settled after the
/// spell has put it there. It is the creature put onto the battlefield this way
/// all the same, and deals damage equal to its power there. Below rules revision
/// 6 it was the power of the card before it entered, without the anthem.
#[test]
fn a_creature_whose_entry_waits_deals_its_damage() {
    for (revision, damage) in [(5, 2), (baylee_core::preset::RULES_REVISION, 3)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::WINDING_CONSTRICTOR, index::GAEA_S_ANTHEM],
            &[index::HILL_GIANT],
            &[index::VIVIEN_S_INVOCATION, index::GRIZZLY_BEARS],
            &[],
        );
        let bears = lk::put_on_top(&mut e, lk::P0, index::GRIZZLY_BEARS);
        let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
        lk::float(&mut e, lk::P0, &[(ManaColor::Green, 7)]);
        cast_with_floating(&mut e, lk::P0, index::VIVIEN_S_INVOCATION);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        lk::drive(&mut e, &[bears, giant], true, 0);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
        assert_eq!(lk::damage_on(&e, giant), damage, "revision {revision}");
    }
}
