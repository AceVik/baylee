#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::CounterKind;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_attacker_gets_the_counter_even_with_a_target() {
    let card = card_index("81a602b6-a4f9-4534-a84e-2fa7556c2309");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::GRIZZLY_BEARS],
            &[index::HILL_GIANT],
            &[],
            &[],
        );
        let attacker = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let defender = lk::obj(&e, P1, index::HILL_GIANT);
        lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
        activate(&mut e, P0, card, 0);
        lk::aim(&mut e, &[attacker], &[]);
        lk::settle(&mut e);
        lk::attack_to_target(&mut e, attacker);
        lk::aim(&mut e, &[defender], &[]);
        lk::go_on(&mut e);
        assert!(is_tapped(&e, defender));
        assert_eq!(
            counters_on(&e, attacker, CounterKind::P1P1),
            u16::from(revision >= 9)
        );
        assert_eq!(
            counters_on(&e, defender, CounterKind::P1P1),
            u16::from(revision < 9)
        );
    }
}
