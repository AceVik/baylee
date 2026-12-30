#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_maximum_is_on_a_single_permanent() {
    use baylee_cards_dsl::CounterKind;
    let card = index::MOXITE_REFINERY;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::HILL_GIANT, index::GRIZZLY_BEARS],
            &[],
            &[],
            &[],
        );
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let giant = lk::obj(&e, P0, index::HILL_GIANT);
        lk::set_counters(&mut e, bear, CounterKind::Charge, 1);
        lk::set_counters(&mut e, giant, CounterKind::Charge, 2);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
        activate(&mut e, P0, card, 0);
        if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
            e.apply(P0, PlayerAction::ChooseMode(1)).unwrap();
        }
        let Pending::ChooseNumber { max, .. } = e.pending() else {
            panic!("expected X, got {:?}", e.pending())
        };
        assert_eq!(*max, if revision >= 9 { 2 } else { 3 });
        if revision >= 9 {
            e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
            if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
                e.apply(P0, PlayerAction::ChooseMode(1)).unwrap();
            }
            lk::aim(&mut e, &[bear], &[]);
            for _ in 0..2 {
                assert!(
                    matches!(e.pending(), Pending::ChooseCards{options,..} if options==&[giant]),
                    "{:?}",
                    e.pending()
                );
                e.apply(
                    P0,
                    PlayerAction::ChooseObjects {
                        objects: vec![giant],
                    },
                )
                .unwrap();
            }
            lk::settle(&mut e);
            assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 2);
            assert_eq!(counters_on(&e, bear, CounterKind::Charge), 1);
            assert_eq!(counters_on(&e, giant, CounterKind::Charge), 0);
        }
    }
}
