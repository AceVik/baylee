#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::CounterKind;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_counter_has_to_be_on_the_target() {
    let card = card_index("287f60a6-e83b-487b-add9-2048a06dcca1");
    for revision in [8, RULES_REVISION] {
        for on_target in [false, true] {
            let mut e = lk::game_at(
                revision,
                SEED,
                &[index::GRIZZLY_BEARS],
                &[index::HILL_GIANT],
                &[card],
                &[],
            );
            let target = lk::obj(&e, P0, index::GRIZZLY_BEARS);
            let other = lk::obj(&e, P1, index::HILL_GIANT);
            lk::set_counters(
                &mut e,
                if on_target { target } else { other },
                CounterKind::P1P1,
                1,
            );
            lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
            lk::cast_at(&mut e, P0, card, &[target], &[]);
            assert_eq!(
                keywords(&e, target).contains(KeywordSet::FLYING.union(KeywordSet::LIFELINK)),
                revision < 9 || on_target
            );
        }
    }
}
