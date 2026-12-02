//! `cards/2005/src/rav/seeds_of_strength.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "dd3d4d96-1e88-49e1-8276-7f62c22ad91a"
fn seeds_of_strength() -> CardIndex {
    card_index("dd3d4d96-1e88-49e1-8276-7f62c22ad91a")
}

/// Seeds of Strength ({G}{W}): three independent "target creature gets +1/+1"
/// clauses may all target the same creature for +3/+3 until end of turn.
#[test]
fn seeds_of_strength_can_target_same_creature_three_times() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[seeds_of_strength()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::White, 1)],
    );
    cast_with_floating(&mut engine, P0, seeds_of_strength());
    lk::aim(&mut engine, &[bears], &[]);
    lk::aim(&mut engine, &[bears], &[]);
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (5, 5), "2/2 + 1/1 + 1/1 + 1/1 -> 5/5");

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));
}

/// The three +1/+1 bonuses can also be split across multiple creatures.
#[test]
fn seeds_of_strength_can_split_targets_across_creatures() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[],
        &[seeds_of_strength()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::White, 1)],
    );
    cast_with_floating(&mut engine, P0, seeds_of_strength());
    lk::aim(&mut engine, &[bears], &[]);
    lk::aim(&mut engine, &[lions], &[]);
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (4, 4), "two pumps on Bears");
    assert_eq!(pt(&engine, lions), (3, 2), "one pump on Lions");
}
