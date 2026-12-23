//! Shifting Grift: two exchanges in one spell, one permanent in both.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("763d60ea-a0ad-4f13-b8a7-aa1515283266")
}

/// "Exchange control of two target creatures" for {2} and "Exchange control
/// of two target artifacts" for {1}: the Ornithopter may be named by both,
/// goes over with the first and comes back with the second.
#[test]
fn an_artifact_creature_is_named_twice() {
    let (thopter, bears, ring) = (index::ORNITHOPTER, index::GRIZZLY_BEARS, index::SOL_RING);
    let mut e = kit::game_now(SEED, &[thopter, ring], &[bears], &[card()], &[]);
    let (mine, stone) = (kit::obj(&e, P0, thopter), kit::obj(&e, P0, ring));
    let theirs = kit::obj(&e, P1, bears);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, P0, card());
    let mut pairs = vec![[mine, stone], [mine, theirs]];
    loop {
        match e.pending().clone() {
            Pending::ChooseCastMode { .. } => {
                let two = choose_cast_kind(&e, CastModeKind::Modes(0b011));
                e.apply(P0, PlayerAction::ChooseMode(two)).unwrap();
            }
            Pending::ChooseTargets {
                options, min, max, ..
            } => {
                assert_eq!((min, max), (2, 2));
                let pair = pairs.pop().unwrap();
                assert!(pair.iter().all(|id| options.contains(id)));
                kit::aim(&mut e, &pair, &[]);
            }
            _ => break,
        }
    }
    assert!(pairs.is_empty());
    kit::settle(&mut e);
    let controller = |id: ObjectId| e.state().object(id).unwrap().controller;
    assert_eq!(controller(theirs), P0, "the Bears came over");
    assert_eq!(controller(stone), P1, "for the Sol Ring");
    assert_eq!(controller(mine), P0, "and the Ornithopter came back");
}
