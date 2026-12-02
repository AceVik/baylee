//! `cards/instants/mv_6/stone_idol_trap.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "47cd98e2-0eaf-4292-a840-c5e8d035c83c"
fn stone_idol_trap() -> CardIndex {
    card_index("47cd98e2-0eaf-4292-a840-c5e8d035c83c")
}

/// Stone Idol Trap (`{5}{R}`): costs `{1}` less per attacking creature,
/// creates a 6/12 colorless Construct artifact creature token with trample,
/// survives the opponent's end step, and exiles itself at your next end step.
#[test]
fn stone_idol_trap_discounts_per_attacker_and_exiles_at_your_next_end_step() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT, index::SERRA_ANGEL],
        &[stone_idol_trap()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);

    // P1 attacks with 3 creatures -> cost reduced from {5}{R} to {2}{R}.
    reach_their_main_phase(&mut engine, P1);
    let _ = lk::attack(&mut engine, &[bears, giant, angel]);
    lk::block(&mut engine, &[]);
    lk::to_step(&mut engine, P0, Step::DeclareBlockers);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    assert!(
        !lk::castable(&engine, P0, stone_idol_trap()),
        "2 mana is one short of the discounted 2R cost"
    );
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    assert!(lk::castable(&engine, P0, stone_idol_trap()));
    cast_with_floating(&mut engine, P0, stone_idol_trap());
    lk::settle(&mut engine);

    let tokens = tokens_of(&engine, P0);
    assert_eq!(tokens.len(), 1);
    let construct = tokens[0];
    assert_eq!(pt(&engine, construct), (6, 12));
    let ch = engine
        .state()
        .object(construct)
        .expect("token")
        .characteristics();
    assert_eq!(ch.colors, ColorSet::EMPTY);
    assert!(ch.types.contains(TypeSet::ARTIFACT));
    assert!(ch.types.contains(TypeSet::CREATURE));
    assert!(ch.subtypes.contains(subtypes::creature::CONSTRUCT));
    assert!(ch.keywords.contains(KeywordSet::TRAMPLE));

    // Survives P1's end step into P0's turn.
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(
        tokens_of(&engine, P0),
        vec![construct],
        "opponent's end step does not exile the Construct token"
    );

    // Exiled at the beginning of P0's own end step.
    reach_their_main_phase(&mut engine, P1);
    assert!(
        tokens_of(&engine, P0).is_empty(),
        "Construct token exiled at P0's end step"
    );
}
