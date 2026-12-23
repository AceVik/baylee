//! `cards/artifacts/mv_4/murderer_s_axe.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn a_discarded_card_equips_it() {
    let card = index::MURDERER_S_AXE;
    let mut e = kit::game_now(
        SEED,
        &[card, index::HILL_GIANT],
        &[],
        &[index::SOL_RING],
        &[],
    );
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    let ring = in_hand(&e, P0, index::SOL_RING).unwrap();
    activate(&mut e, P0, card, 0);
    kit::aim(&mut e, &[giant], &[]);
    kit::resolve_with(&mut e, &[ring]);
    assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
    assert_eq!(pt(&e, giant), (5, 5));
}
