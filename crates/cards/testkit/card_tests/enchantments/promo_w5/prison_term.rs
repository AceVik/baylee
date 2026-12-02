//! Tests for `Prison Term` (`31caa417-12f7-468b-9f3a-ccfb80e5bc2f`).
use super::*;

fn prison_term() -> CardIndex {
    card_index("31caa417-12f7-468b-9f3a-ccfb80e5bc2f")
}

#[test]
fn prison_term_locks_target_and_can_reattach_to_new_opponent_creature() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(542, plains())
        .battlefield(0, &[plains(), plains(), plains(), grizzly_bears()])
        .battlefield(1, &[prodigal_sorcerer(), island(), island(), island()])
        .hand(0, &[prison_term()])
        .hand(1, &[coral_commando()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tim = on_battlefield(&engine, p1, prodigal_sorcerer()).unwrap();
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let term = w5_cast_aura(&mut engine, p0, prison_term(), tim);

    let blockers = attack_and_collect_blocks(&mut engine, bears, p1);
    assert!(!blockers.iter().any(|b| b.blocker == tim));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    reach_their_main_phase(&mut engine, p1);
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected p1 main phase priority")
    };
    assert!(!legal.abilities.iter().any(|(id, _)| *id == tim));

    // P1 casts a new creature -> Prison Term moves to it, freeing Prodigal Sorcerer.
    cast_from_hand(&mut engine, p1, coral_commando());
    w5_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    let commando = on_battlefield(&engine, p1, coral_commando()).unwrap();
    assert_eq!(
        engine.state().object(term).unwrap().attached_to,
        Some(commando)
    );
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected p1 priority")
    };
    assert!(legal.abilities.iter().any(|(id, _)| *id == tim));
}
