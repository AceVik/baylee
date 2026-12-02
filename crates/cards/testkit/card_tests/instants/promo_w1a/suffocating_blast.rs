//! `cards/sets/2001/src/apc/suffocating_blast.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "2a9d9433-7b0f-45a3-88aa-9fd7e410c224"
fn suffocating_blast() -> CardIndex {
    card_index("2a9d9433-7b0f-45a3-88aa-9fd7e410c224")
}

/// `Suffocating Blast` ({1}{U}{U}{R}): counters target spell and deals 3 damage
/// to target creature.
#[test]
fn suffocating_blast_counters_spell_and_deals_three_to_creature() {
    let mut engine = lk::game(
        SEED,
        &[index::HILL_GIANT],
        &[],
        &[index::SOL_RING],
        &[suffocating_blast()],
    );
    let giant = lk::obj(&engine, P0, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::Colorless, 1)]);
    cast_with_floating(&mut engine, P0, index::SOL_RING);
    let ring_spell = on_stack(&engine, index::SOL_RING).expect("Sol Ring on stack");

    lk::pass_once(&mut engine);
    lk::float(
        &mut engine,
        P1,
        &[(ManaColor::Blue, 3), (ManaColor::Red, 1)],
    );
    cast_with_floating(&mut engine, P1, suffocating_blast());

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected spell target prompt, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![ring_spell]);
    lk::aim(&mut engine, &[ring_spell], &[]);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected creature target prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(options, vec![giant]);
    lk::aim(&mut engine, &[giant], &[]);
    lk::settle(&mut engine);

    assert!(on_battlefield(&engine, P0, index::SOL_RING).is_none());
    assert!(in_graveyard(&engine, P0, index::SOL_RING).is_some());
    assert!(
        in_graveyard(&engine, P0, index::HILL_GIANT).is_some(),
        "3 damage killed the 3/3 Hill Giant"
    );
}

/// Without a legal creature target, `Suffocating Blast` cannot be cast even
/// when a spell is on the stack.
#[test]
fn suffocating_blast_requires_both_spell_and_creature_targets() {
    let mut engine = lk::game(SEED, &[], &[], &[index::SOL_RING], &[suffocating_blast()]);

    lk::float(&mut engine, P0, &[(ManaColor::Colorless, 1)]);
    cast_with_floating(&mut engine, P0, index::SOL_RING);
    lk::pass_once(&mut engine);
    lk::float(
        &mut engine,
        P1,
        &[(ManaColor::Blue, 3), (ManaColor::Red, 1)],
    );

    assert!(
        !lk::castable(&engine, P1, suffocating_blast()),
        "both a spell and a creature target are required"
    );
}
