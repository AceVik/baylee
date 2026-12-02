//! `cards/2006/src/gpt/leap_of_flame.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "cf3b1070-2c08-49b9-aa78-fe676fab38aa"
fn leap_of_flame() -> CardIndex {
    card_index("cf3b1070-2c08-49b9-aa78-fe676fab38aa")
}

/// Leap of Flame ({U}{R}, Replicate {U}{R}): replicates to give two separate
/// creatures +1/+0, flying, and first strike until end of turn, wearing off at
/// cleanup.
#[test]
fn leap_of_flame_replicates_across_two_creatures_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[],
        &[leap_of_flame()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Red, 2)],
    );
    cast_replicated(&mut engine, P0, leap_of_flame(), 1);
    lk::aim(&mut engine, &[bears], &[]);

    engine.apply(P0, PlayerAction::PassPriority).unwrap();
    engine.apply(P1, PlayerAction::PassPriority).unwrap();
    lk::aim(&mut engine, &[lions], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (3, 2));
    assert_eq!(pt(&engine, lions), (3, 1));
    assert!(keywords(&engine, bears).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, bears).contains(KeywordSet::FIRST_STRIKE));
    assert!(keywords(&engine, lions).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, lions).contains(KeywordSet::FIRST_STRIKE));

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, lions), (2, 1));
    assert!(!keywords(&engine, bears).contains(KeywordSet::FLYING));
    assert!(!keywords(&engine, bears).contains(KeywordSet::FIRST_STRIKE));
}

/// Keeping a replicated copy on the same target stacks the +1/+0 bonus.
#[test]
fn leap_of_flame_replicated_on_same_creature_stacks_power() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[],
        &[leap_of_flame()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Red, 2)],
    );
    cast_replicated(&mut engine, P0, leap_of_flame(), 1);
    lk::aim(&mut engine, &[bears], &[]);

    engine.apply(P0, PlayerAction::PassPriority).unwrap();
    engine.apply(P1, PlayerAction::PassPriority).unwrap();
    // Keep original target by passing empty retarget choice.
    lk::aim(&mut engine, &[], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (4, 2), "+1/+0 twice -> 4/2");
}
