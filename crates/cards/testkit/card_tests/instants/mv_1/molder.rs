//! `cards/instants/mv_1/molder.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn it_destroys_an_artifact_of_that_value_and_gains_it_as_life() {
    let card = index::MOLDER;
    let mut e = kit::game_now(
        SEED,
        &[],
        &[index::SOL_RING, index::GRIZZLY_BEARS],
        &[card],
        &[],
    );
    let ring = kit::obj(&e, P1, index::SOL_RING);
    let life = kit::life(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, card);
    kit::resolve_with(&mut e, &[ring]);
    assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
    assert_eq!(kit::life(&e, P0), life + 1);
}
