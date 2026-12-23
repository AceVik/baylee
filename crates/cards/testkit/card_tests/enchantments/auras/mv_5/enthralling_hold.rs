//! Enthralling Hold: a tapped creature to begin with, and any creature after.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2f94cb83-1f48-4293-b219-67830c074aeb")
}

/// The untapped Bears are not offered; the Giant untapped in answer to the
/// spell is still taken, and stays while he is untapped.
#[test]
fn only_a_tapped_creature_can_be_chosen() {
    let (giant, bears) = (index::HILL_GIANT, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[], &[giant, bears], &[card()], &[]);
    let target = kit::obj(&e, P1, giant);
    e.dev_state_mut(P0).unwrap().set_tapped(target, true);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen: {:?}", e.pending());
    };
    assert_eq!(options, vec![target]);
    kit::aim(&mut e, &[target], &[]);
    e.dev_state_mut(P0).unwrap().set_tapped(target, false);
    kit::settle(&mut e);
    assert_eq!(kit::obj(&e, P0, giant), target);
    kit::next_main(&mut e, P0);
    assert_eq!(kit::obj(&e, P0, giant), target, "the Aura stays");
}
