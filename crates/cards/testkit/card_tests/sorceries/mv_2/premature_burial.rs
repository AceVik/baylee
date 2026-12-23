//! Premature Burial: only what entered since your last turn ended.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("78d47e49-42bf-404d-b47b-3fbea765ca9a")
}

/// The Giant cast in their turn is a target, the Ogre that was there in yours
/// is not, and neither is the black Knight.
#[test]
fn only_a_newcomer_is_buried() {
    let theirs = [index::HILL_GIANT, index::BLACK_KNIGHT];
    let mut e = kit::game_now(SEED, &[], &[index::GRAY_OGRE], &[card()], &theirs);
    kit::next_main(&mut e, P1);
    for creature in theirs {
        kit::cast_at(&mut e, P1, creature, &[], &[]);
    }
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::next_main(&mut e, P0);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen: {:?}", e.pending());
    };
    assert_eq!(options, vec![giant]);
    kit::aim(&mut e, &[giant], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
}
