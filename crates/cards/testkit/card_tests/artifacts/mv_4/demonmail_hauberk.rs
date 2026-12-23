//! `cards/artifacts/mv_4/demonmail_hauberk.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn a_sacrificed_creature_equips_another() {
    let card = index::DEMONMAIL_HAUBERK;
    let mut e = kit::game_now(
        SEED,
        &[card, index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[],
        &[],
        &[],
    );
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    activate(&mut e, P0, card, 0);
    kit::aim(&mut e, &[giant], &[]);
    kit::resolve_with(&mut e, &[bears]);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(pt(&e, giant), (7, 5));
}
