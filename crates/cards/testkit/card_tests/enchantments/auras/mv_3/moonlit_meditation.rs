//! `moonlit_meditation.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The first tokens of a turn may be copies of the enchanted permanent, and
/// saying no uses the turn up.
#[test]
fn declining_once_leaves_the_rest_of_the_turn_alone() {
    let meditation = card_index("df702b0c-e011-497f-ae29-9876efac4a4c");
    let alarm = index::RAISE_THE_ALARM;
    for take in [true, false] {
        let mut e = lk::game_now(
            SEED,
            &[index::GRIZZLY_BEARS],
            &[index::ELVISH_MYSTIC],
            &[meditation, alarm, alarm],
            &[],
        );
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::White, 7), (ManaColor::Blue, 1)]);
        cast_with_floating(&mut e, P0, meditation);
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            panic!("a target was expected, got {:?}", e.pending());
        };
        assert_eq!(options, [bears], "only what you control");
        lk::aim(&mut e, &[bears], &[]);
        lk::settle(&mut e);
        lk::cast_until_asked(&mut e, P0, alarm);
        lk::may(&mut e, P0, take);
        let first = if take { "Grizzly Bears" } else { "Soldier" };
        assert_eq!(lk::token_names(&e, P0), [first, first]);
        lk::cast_until_asked(&mut e, P0, alarm);
        assert_eq!(
            lk::token_names(&e, P0),
            [first, first, "Soldier", "Soldier"]
        );
    }
}
