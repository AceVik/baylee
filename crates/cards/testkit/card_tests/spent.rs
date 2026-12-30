//! A false intervening "if" prevents even the target question (CR 603.4).
use super::legends_kit::{self as lk, P0};
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::preset::RULES_REVISION;

pub fn check(card: CardIndex, base: ManaColor, extra: ManaColor, total: u32) {
    for (revision, spent) in [(8, false), (RULES_REVISION, true), (RULES_REVISION, false)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[baylee_core::generated::index::GRIZZLY_BEARS],
            &[card],
            &[],
        );
        lk::float(
            &mut e,
            P0,
            &[(base, total - u32::from(spent)), (extra, u32::from(spent))],
        );
        lk::cast_until_asked(&mut e, P0, card);
        assert!(on_battlefield(&e, P0, card).is_some());
        assert_eq!(
            matches!(
                e.pending(),
                Pending::ChooseTargets { .. } | Pending::ChoosePlayer { .. }
            ),
            revision < 9 || spent,
            "{revision}, {spent}"
        );
    }
}
