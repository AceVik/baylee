//! Tests for `Predatory Advantage` (`24547885-2e2c-4118-9d5e-4058471f289b`).
use super::*;
use baylee_core::generated::subtypes;

fn predatory_advantage() -> CardIndex {
    card_index("24547885-2e2c-4118-9d5e-4058471f289b")
}

#[test]
fn predatory_advantage_creates_lizard_when_opponent_casts_no_creature() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(539, forest())
        .battlefield(0, &[predatory_advantage()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // P0 end step never creates a token; P1 turn 2 end step creates one 2/2 Lizard.
    w5_advance_to_turn_main(&mut engine, 3, p0);
    let lizards = w5_tokens(&engine, p0, subtypes::creature::LIZARD);
    assert_eq!(lizards.len(), 1);
    assert_eq!(pt(&engine, lizards[0]), (2, 2));
}

#[test]
fn predatory_advantage_does_not_trigger_when_opponent_cast_creature() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(540, forest())
        .battlefield(0, &[predatory_advantage()])
        .battlefield(1, &[forest(), forest()])
        .hand(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    cast_from_hand(&mut engine, p1, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);

    w5_advance_to_turn_main(&mut engine, 3, p0);
    assert!(w5_tokens(&engine, p0, subtypes::creature::LIZARD).is_empty());
}
