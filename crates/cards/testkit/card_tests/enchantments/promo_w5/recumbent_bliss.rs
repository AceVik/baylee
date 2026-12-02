//! Tests for `Recumbent Bliss` (`aaea9b83-3db5-4cdb-8e45-5c00a102c3ba`).
use super::*;

fn recumbent_bliss() -> CardIndex {
    card_index("aaea9b83-3db5-4cdb-8e45-5c00a102c3ba")
}

#[test]
fn recumbent_bliss_pacifies_creature_and_offers_upkeep_life() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(545, plains())
        .battlefield(0, &[plains(), plains(), plains(), grizzly_bears()])
        .battlefield(1, &[coral_commando()])
        .hand(0, &[recumbent_bliss()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let commando = on_battlefield(&engine, p1, coral_commando()).unwrap();
    w5_cast_aura(&mut engine, p0, recumbent_bliss(), commando);

    let blockers = attack_and_collect_blocks(&mut engine, bears, p1);
    assert!(!blockers.iter().any(|b| b.blocker == commando));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    // P1 cannot attack with enchanted creature.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let Pending::ChooseAttackers {
        player, attackers, ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseAttackers")
    };
    assert_eq!(player, p1);
    assert!(!attackers.contains(&commando));
    engine
        .apply(p1, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();

    // Turn 3 upkeep: accept gain 1 life.
    w5_answer_may(&mut engine, p0, true);
    w5_advance_to_turn_main(&mut engine, 3, p0);
    assert_eq!(life_of(&engine, p0), 21);
}
