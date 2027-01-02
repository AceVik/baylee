//! `monk_class.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// The second spell is cheaper at level 1; at level 3 the exiled card waits
/// for another spell.
#[test]
fn the_exiled_card_waits_for_another_spell() {
    let class = card_index("65b28ec7-1099-4f9d-8d57-2ffd8a5b0e91");
    let (bears, bolt) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
    let mut e = lk::game_now(SEED, &[class], &[], &[bears, bears, bears, bolt], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    for left in [1, 0] {
        lk::cast_at(&mut e, P0, bears, &[], &[]);
        assert_eq!(lk::pool_total(&e, P0), left);
    }
    lk::float(&mut e, P0, &[(ManaColor::White, 3), (ManaColor::Blue, 2)]);
    activate(&mut e, P0, class, 0);
    lk::resolve_with(&mut e, &[]);
    activate(&mut e, P0, class, 2);
    lk::resolve_with(&mut e, &[]);
    let exiled = lk::put_on_top(&mut e, P0, bolt);
    lk::next_main(&mut e, P0);
    assert_eq!(lk::zone_of(&e, exiled), Zone::Exile);
    let offered = |e: &Engine<RegistryLookup>| matches!(e.pending(), Pending::Priority { legal, .. } if legal.castable.contains(&exiled));
    lk::float(&mut e, P0, &[(ManaColor::Green, 1), (ManaColor::Red, 2)]);
    assert!(!offered(&e));
    lk::cast_at(&mut e, P0, bears, &[], &[]);
    assert!(offered(&e));
}
