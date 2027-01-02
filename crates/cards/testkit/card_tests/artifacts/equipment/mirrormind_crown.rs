//! `mirrormind_crown.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// It does nothing until it is on a creature; then the first tokens of the
/// turn may be copies of that creature.
#[test]
fn the_crown_has_to_be_worn() {
    let crown = card_index("353db389-b829-4e66-85d5-6018bc87c3e0");
    let alarm = index::RAISE_THE_ALARM;
    for worn in [false, true] {
        let mut e = lk::game_now(SEED, &[crown, index::GRIZZLY_BEARS], &[], &[alarm], &[]);
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::White, 4)]);
        if worn {
            lk::use_ability(&mut e, P0, crown, 0, &[bears], &[]);
        }
        lk::cast_until_asked(&mut e, P0, alarm);
        if worn {
            lk::may(&mut e, P0, true);
        }
        let name = if worn { "Grizzly Bears" } else { "Soldier" };
        assert_eq!(lk::token_names(&e, P0), [name, name]);
    }
}
