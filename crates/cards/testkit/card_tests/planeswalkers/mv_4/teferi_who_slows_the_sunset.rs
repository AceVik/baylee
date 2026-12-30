#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_emblem_draw_is_over_when_the_opponent_gets_priority() {
    use baylee_cards_dsl::CounterKind;
    use baylee_engine::turn::Step;
    let card = index::TEFERI_WHO_SLOWS_THE_SUNSET;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &[]);
        let teferi = lk::obj(&e, P0, card);
        lk::set_counters(&mut e, teferi, CounterKind::Loyalty, 8);
        activate(&mut e, P0, card, 2);
        lk::settle(&mut e);
        let before = lk::cards_in_hand(&e, P0);
        lk::to_step(&mut e, P1, Step::Draw);
        assert_eq!(stack_is_empty(&e), revision >= 9);
        assert_eq!(
            lk::cards_in_hand(&e, P0),
            before + usize::from(revision >= 9)
        );
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, P0), before + 1);
    }
}
