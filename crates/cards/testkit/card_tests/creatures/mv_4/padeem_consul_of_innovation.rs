//! Check the intervening condition before anyone receives upkeep priority.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::turn::Step;

#[test]
fn padeem_consul_of_innovation_needs_a_leading_artifact_at_upkeep() {
    let padeem = index::PADEEM_CONSUL_OF_INNOVATION;
    for (revision, ours, theirs, triggers) in [
        (8, vec![padeem, index::ORNITHOPTER], vec![sol_ring()], true),
        (9, vec![padeem, index::ORNITHOPTER], vec![sol_ring()], false),
        (9, vec![padeem], vec![], false),
        (
            9,
            vec![padeem, index::ORNITHOPTER],
            vec![index::ORNITHOPTER],
            true,
        ),
    ] {
        let mut engine = lk::game_at(revision, SEED, &theirs, &ours, &[], &[]);
        lk::to_step(&mut engine, lk::P1, Step::Upkeep);
        assert_eq!(!stack_is_empty(&engine), triggers);
        if revision == 9 && triggers {
            let cards = |game: &Engine<RegistryLookup>| {
                game.state().zones.list(ZoneLocation::Hand(lk::P1)).len()
            };
            let before = cards(&engine);
            pass_until(&mut engine, stack_is_empty);
            assert_eq!(cards(&engine), before + 1);
        }
    }
}
