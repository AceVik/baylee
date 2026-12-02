//! `cards/2006/src/gpt/parallectric_feedback.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "a01071c5-aca5-4faa-8a8a-30b50b642f42"
fn parallectric_feedback() -> CardIndex {
    card_index("a01071c5-aca5-4faa-8a8a-30b50b642f42")
}

/// Parallectric Feedback ({3}{R}): deals damage to target spell's controller
/// equal to that spell's mana value without countering the spell.
#[test]
fn parallectric_feedback_deals_target_spell_mv_to_its_controller() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[parallectric_feedback()],
        &[index::SERRA_ANGEL],
    );

    reach_their_main_phase(&mut engine, P1);
    lk::float(
        &mut engine,
        P1,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut engine, P1, index::SERRA_ANGEL);
    let angel = on_stack(&engine, index::SERRA_ANGEL).expect("Serra Angel on stack");
    engine.apply(P1, PlayerAction::PassPriority).unwrap();

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 3)],
    );
    lk::cast_at(&mut engine, P0, parallectric_feedback(), &[angel], &[]);

    assert_eq!(
        lk::life(&engine, P1),
        15,
        "Serra Angel (MV 5) causes 5 damage to its controller"
    );
    assert_eq!(
        lk::zone_of(&engine, angel),
        Zone::Battlefield,
        "Parallectric Feedback does not counter the targeted spell"
    );
}
