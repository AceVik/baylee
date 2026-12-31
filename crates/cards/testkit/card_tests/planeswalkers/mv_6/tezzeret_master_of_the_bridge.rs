#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_artifacts_enter_together_from_exile() {
    for revision in [8, RULES_REVISION] {
        let card = index::TEZZERET_MASTER_OF_THE_BRIDGE;
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[],
            &[index::SOL_RING, index::SCULPTING_STEEL],
            &[],
        );
        lk::put_on_top(&mut e, P0, index::SCULPTING_STEEL);
        let ring = lk::put_on_top(&mut e, P0, index::SOL_RING);
        let tezzeret = lk::obj(&e, P0, card);
        lk::set_counters(&mut e, tezzeret, baylee_cards_dsl::CounterKind::Loyalty, 8);
        activate(&mut e, P0, card, 3);
        lk::go_on(&mut e);
        if revision == 8 {
            assert!(matches!(e.pending(),Pending::ChooseTargets{options,..} if options==&[ring]));
        } else {
            lk::settle(&mut e);
            assert_eq!(lk::obj(&e, P0, index::SOL_RING), ring);
            assert!(on_battlefield(&e, P0, index::SCULPTING_STEEL).is_some());
        }
    }
}
