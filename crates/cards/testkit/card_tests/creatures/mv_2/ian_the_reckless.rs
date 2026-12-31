#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::CounterKind;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_controller_and_the_target_each_take_the_hit() {
    let card = card_index("0727ce6a-aae2-4ddc-9e6c-b18011c5bd37");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[index::COLOSSAL_DREADMAW],
            &[],
            &[],
        );
        let ian = lk::obj(&e, P0, card);
        let target = lk::obj(&e, P1, index::COLOSSAL_DREADMAW);
        lk::set_counters(&mut e, ian, CounterKind::P1P1, 1);
        lk::attack_to_target(&mut e, ian);
        lk::aim(&mut e, &[target], &[]);
        lk::go_on(&mut e);
        lk::may(&mut e, P0, true);
        assert_eq!(lk::damage_on(&e, target), if revision >= 9 { 3 } else { 0 });
        assert_eq!(lk::life(&e, P0), if revision >= 9 { 17 } else { 14 });
    }
}
