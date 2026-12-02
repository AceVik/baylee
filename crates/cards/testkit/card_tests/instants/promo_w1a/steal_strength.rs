//! `cards/sets/2000/src/pcy/steal_strength.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "e67434e6-5408-416a-be19-64291fca8e3e"
fn steal_strength() -> CardIndex {
    card_index("e67434e6-5408-416a-be19-64291fca8e3e")
}

/// `Steal Strength` ({1}{B}): requires two distinct target creatures, gives the
/// first +1/+1 and the second -1/-1 until end of turn.
#[test]
fn steal_strength_pumps_first_and_shrinks_another_creature_until_eot() {
    let mut single = lk::game(SEED, &[index::GRIZZLY_BEARS], &[], &[steal_strength()], &[]);
    lk::float(&mut single, P0, &[(ManaColor::Black, 2)]);
    assert!(
        !lk::castable(&single, P0, steal_strength()),
        "cannot be cast with only one creature on the battlefield"
    );

    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[steal_strength()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut engine, P0, steal_strength());
    lk::aim(&mut engine, &[bears], &[]);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected second target prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![giant],
        "first target is excluded from 'Another target creature'"
    );
    lk::aim(&mut engine, &[giant], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (3, 3), "first target gets +1/+1");
    assert_eq!(pt(&engine, giant), (2, 2), "second target gets -1/-1");

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, giant), (3, 3));
}
