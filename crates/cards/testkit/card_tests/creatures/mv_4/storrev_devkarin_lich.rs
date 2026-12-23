//! Storrev, Devkarin Lich: a creature of an earlier fight comes back, not of
//! this one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("159098f1-172f-408e-a962-86763a29a8e1")
}

/// The Elves that die in the same combat are no target; the Bears that lay
/// there are.
#[test]
fn the_dead_of_this_combat_stay_where_they_are() {
    let (elves, giant) = (index::LLANOWAR_ELVES, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[card(), elves], &[giant], &[], &[]);
    let old = kit::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    let attackers = [kit::obj(&e, P0, card()), kit::obj(&e, P0, elves)];
    let blocker = kit::obj(&e, P1, giant);
    kit::attack(&mut e, &attackers);
    kit::block(&mut e, &[(blocker, attackers[1])]);
    assert_eq!(kit::until_asked(&mut e), P0);
    assert_eq!(kit::zone_of(&e, attackers[1]), Zone::Graveyard);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen: {:?}", e.pending());
    };
    assert_eq!(options, vec![old]);
    kit::aim(&mut e, &[old], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, old), Zone::Hand);
}
