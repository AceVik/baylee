//! `cards/2006/src/gpt/pyromatics.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "9c01e2a6-61e7-455c-b09f-8c0de2266782"
fn pyromatics() -> CardIndex {
    card_index("9c01e2a6-61e7-455c-b09f-8c0de2266782")
}

/// Pyromatics ({1}{R}, Replicate {1}{R}): deals 1 damage to any target, and
/// when replicated twice can retarget one copy to a creature while letting the
/// remaining copy and original hit a player.
#[test]
fn pyromatics_replicates_to_split_damage_between_creature_and_player() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::LLANOWAR_ELVES],
        &[pyromatics()],
        &[],
    );
    let elves = lk::obj(&engine, P1, index::LLANOWAR_ELVES);

    // Base {1}{R} + two replicates of {1}{R} = {3}{R}{R}{R}.
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 3), (ManaColor::Colorless, 3)],
    );
    cast_replicated(&mut engine, P0, pyromatics(), 2);
    lk::aim(&mut engine, &[], &[P1]);

    // Replicate trigger resolves: retarget copy 1 to Llanowar Elves, keep copy 2 on P1.
    engine.apply(P0, PlayerAction::PassPriority).unwrap();
    engine.apply(P1, PlayerAction::PassPriority).unwrap();
    lk::aim(&mut engine, &[elves], &[]);
    lk::aim(&mut engine, &[], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::pool_total(&engine, P0), 0);
    assert_eq!(
        lk::zone_of(&engine, elves),
        Zone::Graveyard,
        "1 damage copy killed 1/1 Llanowar Elves"
    );
    assert_eq!(
        lk::life(&engine, P1),
        18,
        "original + second copy dealt 2 total damage to P1"
    );
}
