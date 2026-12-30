#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};

#[test]
fn commander_s_insight_counts_the_target_s_casts() {
    let card = card_index("54d7d7f8-22cd-4859-b203-924d248b422b");
    for revision in [8, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[], &[card], &[]);
        e.dev_state_mut(P0).unwrap().commander_casts[0] = 1;
        e.dev_state_mut(P0).unwrap().commander_casts[1] = 3;
        let hand = e.state().zones.list(ZoneLocation::Hand(P1)).len();
        lk::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
        cast_with_floating(&mut e, P0, card);
        e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
        lk::aim_player(&mut e, P1);
        pass_until(&mut e, stack_is_empty);
        assert_eq!(
            e.state().zones.list(ZoneLocation::Hand(P1)).len() - hand,
            if revision >= 9 { 5 } else { 3 }
        );
    }
}
