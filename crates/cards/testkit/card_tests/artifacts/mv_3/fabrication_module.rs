//! `fabrication_module.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "Whenever you get one or more {E}": one counter for two energy that come
/// at one time, one for its own ability.
#[test]
fn energy_makes_a_counter() {
    let module = card_index("b057c8ff-f169-41cd-a594-026f1a6cb0f9");
    let bears = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(
        SEED,
        &[module, bears],
        &[],
        &[index::ATTUNE_WITH_AETHER],
        &[],
    );
    let id = lk::obj(&e, P0, bears);
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, index::ATTUNE_WITH_AETHER);
    lk::resolve_with(&mut e, &[id]);
    assert_eq!(counters_on(&e, id, CounterKind::P1P1), 1);
    lk::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
    activate(&mut e, P0, module, 1);
    lk::resolve_with(&mut e, &[id]);
    assert_eq!(counters_on(&e, id, CounterKind::P1P1), 2);
}
