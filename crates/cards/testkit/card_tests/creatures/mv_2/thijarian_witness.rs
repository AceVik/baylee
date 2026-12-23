//! Thijarian Witness: who dies alone in combat is exiled, and leaves a clue.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d273033b-3b8b-4ce9-afe8-208d82dd20f1")
}

/// "If it was attacking or blocking alone": one attacker that dies is, one of
/// two is not, and one that dies in a main phase is not either.
#[test]
fn who_dies_alone_leaves_a_clue() {
    let (bears, elves) = (index::GRIZZLY_BEARS, index::LLANOWAR_ELVES);
    for (attackers, alone) in [(1, true), (2, false), (0, false)] {
        let board = [card(), bears, elves];
        let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
        let ids = [kit::obj(&e, P0, bears), kit::obj(&e, P0, elves)];
        if attackers > 0 {
            kit::attack(&mut e, &ids[..attackers]);
        }
        bury(&mut e, &[ids[0]]);
        if attackers > 0 {
            kit::block(&mut e, &[]);
        }
        kit::pass_once(&mut e);
        kit::settle(&mut e);
        let zone = if alone { Zone::Exile } else { Zone::Graveyard };
        assert_eq!(kit::zone_of(&e, ids[0]), zone, "{attackers} attacking");
        assert_eq!(tokens_of(&e, P0).len(), usize::from(alone));
    }
}
