//! Dream Leash: any tapped permanent, a land or an artifact too.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b7fde102-7b89-48c7-818c-bdf0eb33c2ee")
}

/// The tapped Sol Ring is offered beside no untapped permanent, and it comes
/// over.
#[test]
fn a_tapped_artifact_comes_over() {
    let ring = index::SOL_RING;
    let board = [ring, index::FOREST, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &[], &board, &[card()], &[]);
    let target = kit::obj(&e, P1, ring);
    e.dev_state_mut(P0).unwrap().set_tapped(target, true);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen: {:?}", e.pending());
    };
    assert_eq!(options, vec![target]);
    kit::aim(&mut e, &[target], &[]);
    e.dev_state_mut(P0).unwrap().set_tapped(target, false);
    kit::settle(&mut e);
    assert_eq!(kit::obj(&e, P0, ring), target);
}
