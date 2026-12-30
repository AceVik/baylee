#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_steel_cannot_copy_the_ring_returning_beside_it() {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[index::SCRAP_MASTERY, index::SOL_RING],
            &[index::SCULPTING_STEEL],
        );
        let ring = hand_to_graveyard(&mut e, P0, index::SOL_RING);
        hand_to_graveyard(&mut e, P1, index::SCULPTING_STEEL);
        lk::float(&mut e, P0, &[(ManaColor::Red, 5)]);
        lk::cast_until_asked(&mut e, P0, index::SCRAP_MASTERY);
        if revision == 8 {
            assert!(matches!(e.pending(),Pending::ChooseTargets{options,..} if options==&[ring]));
        } else {
            lk::settle(&mut e);
            assert_eq!(lk::obj(&e, P0, index::SOL_RING), ring);
            assert!(on_battlefield(&e, P1, index::SCULPTING_STEEL).is_some());
        }
    }
}
