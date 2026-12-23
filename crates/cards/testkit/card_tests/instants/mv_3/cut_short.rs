//! Cut Short: a planeswalker that was used this turn, or a tapped creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("428d131c-b0fa-4e96-9c02-e2e6714357b9")
}

/// Before anything is activated only the tapped creature is a target.
#[test]
fn a_planeswalker_is_a_target_once_it_was_activated() {
    for used in [false, true] {
        let board = [index::JACE_BELEREN, index::HILL_GIANT, index::GRIZZLY_BEARS];
        let mut e = kit::game_now(SEED, &board, &[], &[card()], &[]);
        let [walker, giant, _] = board.map(|c| kit::obj(&e, P0, c));
        e.dev_state_mut(P0).unwrap().set_tapped(giant, true);
        if used {
            activate(&mut e, P0, index::JACE_BELEREN, 0);
            kit::settle(&mut e);
        }
        cast_with_floating(&mut e, P0, card());
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            panic!("a target is chosen: {:?}", e.pending());
        };
        let expected = if used {
            vec![walker, giant]
        } else {
            vec![giant]
        };
        assert_eq!(options, expected, "used: {used}");
        kit::aim(&mut e, &[expected[0]], &[]);
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, expected[0]), Zone::Graveyard);
    }
}
