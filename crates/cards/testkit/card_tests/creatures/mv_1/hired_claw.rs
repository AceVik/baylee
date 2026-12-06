//! `cards/creatures/mv_1/hired_claw.rs`, played (report 01a23566).
//!
//! Hired Claw: "Whenever you attack with one or more Lizards, this creature
//! deals 1 damage to target opponent."

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn hired_claw() -> CardIndex {
    card_index("031cfc7d-8bda-454b-b88a-15d3f5fe47e2")
}

fn viashino_warrior() -> CardIndex {
    card_index("f46e06e2-1658-4bec-b94e-91935cc667fb")
}

/// Hired Claw and another Lizard attack together: "one or more" means the
/// trigger fires once, so the opponent loses exactly 1 life from it.
#[test]
fn hired_claw_triggers_once_when_two_lizards_attack_together() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[hired_claw(), viashino_warrior()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let claw = on_battlefield(&engine, p0, hired_claw()).expect("Hired Claw");
    let lizard = on_battlefield(&engine, p0, viashino_warrior()).expect("the other Lizard");
    let life_before = engine.state().players[1].life;

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(claw, Defender::Player(p1)), (lizard, Defender::Player(p1))],
            },
        )
        .expect("both Lizards attack");

    // Resolve the trigger(s) before any combat damage is dealt: stop when
    // the stack is empty again, answering a target choice if one is asked.
    let mut resolved = 0;
    for _ in 0..16 {
        match engine.pending().clone() {
            Pending::ChooseTargets { .. } => {
                let (player, action) = answer_one(&engine)
                    .unwrap_or_else(|rest| panic!("unanswerable target choice: {rest:?}"));
                engine.apply(player, action).expect("a legal target");
            }
            Pending::Priority { player, .. } => {
                if stack_is_empty(&engine) {
                    break;
                }
                engine.apply(player, PlayerAction::PassPriority).unwrap();
                resolved += 1;
            }
            other => panic!("unexpected while resolving the trigger: {other:?}"),
        }
    }
    assert!(resolved >= 1, "Hired Claw's trigger was on the stack");
    assert_eq!(
        engine.state().players[1].life,
        life_before - 1,
        "one trigger, one damage: exactly 1 life lost before combat damage"
    );
}
