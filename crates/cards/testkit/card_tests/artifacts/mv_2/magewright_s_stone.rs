//! Magewright's Stone: a creature with a {T} ability stands up again.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9e500094-c430-4c10-89cc-97f4f18b08bc")
}

/// The Elves and Prodigal Sorcerer have one, the Bears do not.
#[test]
fn only_a_creature_with_a_tap_ability() {
    let board = [
        card(),
        index::LLANOWAR_ELVES,
        index::PRODIGAL_SORCERER,
        index::GRIZZLY_BEARS,
    ];
    let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
    let [_, elves, sorcerer, _] = board.map(|c| kit::obj(&e, P0, c));
    e.dev_state_mut(P0).unwrap().set_tapped(sorcerer, true);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, P0, card(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen: {:?}", e.pending());
    };
    assert_eq!(options, vec![elves, sorcerer]);
    kit::aim(&mut e, &[sorcerer], &[]);
    kit::settle(&mut e);
    assert!(!kit::tapped(&e, sorcerer));
}
