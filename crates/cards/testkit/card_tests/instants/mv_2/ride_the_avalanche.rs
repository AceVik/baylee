#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_second_creature_needs_its_own_flash() {
    let ride = index::RIDE_THE_AVALANCHE;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::HILL_GIANT],
            &[],
            &[ride, index::MEMNITE, index::GRIZZLY_BEARS],
            &[],
        );
        lk::to_step(&mut e, P0, baylee_engine::turn::Step::End);
        lk::float(&mut e, P0, &[(ManaColor::Green, 3), (ManaColor::Blue, 1)]);
        lk::cast_at(&mut e, P0, ride, &[], &[]);
        assert!(lk::castable(&e, P0, index::MEMNITE));
        cast_with_floating(&mut e, P0, index::MEMNITE);
        lk::go_on(&mut e);
        if matches!(e.pending(), Pending::ChooseTargets { .. }) {
            lk::aim(&mut e, &[], &[]);
        }
        lk::settle(&mut e);
        assert_eq!(lk::castable(&e, P0, index::GRIZZLY_BEARS), revision < 9);
    }
}
