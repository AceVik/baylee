#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn returning_the_only_large_creature_removes_the_draw_offer() {
    let card = card_index("4770ec88-bc7b-457e-8f67-ae46e2cf4caa");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::COLOSSAL_DREADMAW],
            &[],
            &[card],
            &[],
        );
        let target = lk::obj(&e, P0, index::COLOSSAL_DREADMAW);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
        lk::announce(&mut e, P0, card, 0, 0, &[target], &[]);
        lk::go_on(&mut e);
        assert_eq!(matches!(e.pending(), Pending::YesNo { .. }), revision < 9);
        if revision < 9 {
            lk::may(&mut e, P0, true);
        }
        assert_eq!(lk::cards_in_hand(&e, P0), if revision >= 9 { 1 } else { 2 });
    }
}
