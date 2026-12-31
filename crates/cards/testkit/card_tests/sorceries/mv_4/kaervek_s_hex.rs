use super::*;
use baylee_cards_dsl::CounterKind;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn one_shield_prevents_both_points_to_a_green_bear() {
    let card = card_index("7c69cb2b-14f1-4215-aba8-c107493c3036");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[index::GRIZZLY_BEARS], &[card], &[]);
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::set_counters(&mut e, bear, CounterKind::Shield, 1);
        lk::float(&mut e, P0, &[(ManaColor::Black, 4)]);
        lk::cast_at(&mut e, P0, card, &[], &[]);
        assert_eq!(lk::damage_on(&e, bear), 0);
        assert_eq!(counters_on(&e, bear, CounterKind::Shield), 0);
    }
}
