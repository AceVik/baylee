#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn omitting_the_second_target_skips_the_offer() {
    let card = card_index("77b6a3db-c098-4b06-bc7f-136eef892d30");
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &[index::COLOSSAL_DREADMAW],
        &[index::HILL_GIANT],
        &[card, index::GRIZZLY_BEARS],
        &[],
    );
    let target = lk::obj(&e, P1, index::HILL_GIANT);
    let grave = lk::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, P0, card);
    lk::aim(&mut e, &[target], &[]);
    lk::aim(&mut e, &[], &[]);
    lk::go_on(&mut e);
    assert!(stack_is_empty(&e));
    assert_eq!(lk::zone_of(&e, grave), Zone::Graveyard);
}

#[test]
fn naming_a_graveyard_target_still_allows_declining_its_return() {
    let card = card_index("77b6a3db-c098-4b06-bc7f-136eef892d30");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::COLOSSAL_DREADMAW],
            &[index::HILL_GIANT],
            &[card, index::GRIZZLY_BEARS],
            &[],
        );
        let target = lk::obj(&e, P1, index::HILL_GIANT);
        let grave = lk::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Black, 5)]);
        cast_with_floating(&mut e, P0, card);
        lk::aim(&mut e, &[target], &[]);
        lk::aim(&mut e, &[grave], &[]);
        lk::go_on(&mut e);
        assert_eq!(matches!(e.pending(), Pending::YesNo { .. }), revision >= 9);
        if revision >= 9 {
            lk::may(&mut e, P0, false);
        }
        lk::settle(&mut e);
        assert_eq!(
            lk::zone_of(&e, grave),
            if revision >= 9 {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
    }
}
