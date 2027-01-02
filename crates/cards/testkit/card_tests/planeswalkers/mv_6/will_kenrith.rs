//! `will_kenrith.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Target player gets an emblem": whoever has it copies their own spells, and
/// nobody else's are copied.
#[test]
fn the_emblem_copies_its_owners_spells() {
    let will = card_index("20dbfc9a-172e-4065-bfde-d40de3131787");
    for owner in [P0, P1] {
        let hand = [index::SHOCK];
        let mut e = lk::game_now(SEED, &[will], &[], &hand, &hand);
        let walker = lk::obj(&e, P0, will);
        lk::set_counters(&mut e, walker, CounterKind::Loyalty, 9);
        lk::use_ability(&mut e, P0, will, 3, &[], &[owner]);
        for (caster, aimed_at) in [(P0, P1), (P1, P0)] {
            if caster == P1 {
                lk::pass_once(&mut e);
            }
            lk::float(&mut e, caster, &[(ManaColor::Red, 1)]);
            cast_with_floating(&mut e, caster, index::SHOCK);
            lk::aim(&mut e, &[], &[aimed_at]);
            lk::resolve_with(&mut e, &[]);
            let damage = if caster == owner { 4 } else { 2 };
            assert_eq!(lk::life(&e, aimed_at), 20 - damage, "{caster:?}'s Shock");
        }
    }
}

/// The player who drew the two cards pays {2} less, and nobody else.
#[test]
fn the_target_draws_and_casts_for_less() {
    let will = card_index("20dbfc9a-172e-4065-bfde-d40de3131787");
    for (who, cheaper) in [(P0, true), (P1, false)] {
        let mut e = lk::game_now(SEED, &[will], &[], &[index::DIVINATION], &[]);
        let held = lk::cards_in_hand(&e, who);
        lk::use_ability(&mut e, P0, will, 2, &[], &[who]);
        assert_eq!(lk::cards_in_hand(&e, who), held + 2);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        assert_eq!(lk::castable(&e, P0, index::DIVINATION), cheaper);
    }
}
