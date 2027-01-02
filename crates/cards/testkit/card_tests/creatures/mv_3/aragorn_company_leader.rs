//! `aragorn_company_leader.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// Another Ring-bearer gives Aragorn a counter, and the counter's kind goes on
/// to one other creature.
#[test]
fn a_counter_is_shared() {
    let aragorn = card_index("1b841e8f-9484-4737-bd37-dfa11bd06883");
    let bears = index::GRIZZLY_BEARS;
    for bearer in [aragorn, bears] {
        let mut e = lk::game_now(SEED, &[aragorn, bears], &[], &[index::BIRTHDAY_ESCAPE], &[]);
        let (id, other) = (lk::obj(&e, P0, aragorn), lk::obj(&e, P0, bears));
        let chosen = lk::obj(&e, P0, bearer);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut e, P0, index::BIRTHDAY_ESCAPE);
        lk::resolve_with(&mut e, &[chosen, other]);
        let counters = |id| {
            [
                CounterKind::FirstStrike,
                CounterKind::Vigilance,
                CounterKind::Deathtouch,
                CounterKind::Lifelink,
            ]
            .map(|kind| counters_on(&e, id, kind))
        };
        let put = u16::from(bearer == bears);
        assert_eq!(counters(id).iter().sum::<u16>(), put);
        assert_eq!(counters(id), counters(other));
    }
}
