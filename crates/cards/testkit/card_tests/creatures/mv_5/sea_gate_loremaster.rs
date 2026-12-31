#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_loremaster_counts_the_kindred_ally() {
    for revision in [8, RULES_REVISION] {
        let card = index::SEA_GATE_LOREMASTER;
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::FIRDOCH_CORE, index::SOL_RING],
            &[],
            &[],
            &[],
        );
        let before = lk::cards_in_hand(&e, P0);
        activate(&mut e, P0, card, 0);
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, P0), before + 2);
    }
}
