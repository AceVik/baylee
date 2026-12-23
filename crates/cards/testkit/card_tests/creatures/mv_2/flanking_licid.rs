//! `cards/creatures/mv_2/flanking_licid.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The Licid becomes an Aura and its host gains flanking; {R} ends it.
#[test]
fn the_licid_gives_its_host_flanking_until_red_is_paid() {
    let licid = index::FLANKING_LICID;
    let mut e = kit::game_now(SEED, &[licid, index::GRIZZLY_BEARS], &[], &[], &[]);
    let source = kit::obj(&e, P0, licid);
    let host = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    assert!(types(&e, source).contains(TypeSet::CREATURE));
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::use_ability(&mut e, P0, licid, 0, &[host], &[]);
    assert_eq!(e.state().object(source).unwrap().attached_to, Some(host));
    assert!(!types(&e, source).contains(TypeSet::CREATURE));
    assert!(keywords(&e, host).contains(KeywordSet::FLANKING));
}
