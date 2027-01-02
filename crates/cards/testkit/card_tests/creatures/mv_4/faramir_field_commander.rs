//! `faramir_field_commander.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "If you chose a creature other than Faramir as your Ring-bearer, create a
/// 1/1 white Human Soldier creature token."
#[test]
fn another_bearer_brings_a_soldier() {
    let faramir = card_index("adeed5e8-9019-4740-83ea-67dcd754e194");
    let bears = index::GRIZZLY_BEARS;
    for (bearer, soldiers) in [(faramir, 0), (bears, 1)] {
        let mut e = lk::game_now(SEED, &[faramir, bears], &[], &[index::BIRTHDAY_ESCAPE], &[]);
        let chosen = lk::obj(&e, P0, bearer);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut e, P0, index::BIRTHDAY_ESCAPE);
        lk::resolve_with(&mut e, &[chosen]);
        assert_eq!(lk::token_names(&e, P0).len(), soldiers);
    }
}
