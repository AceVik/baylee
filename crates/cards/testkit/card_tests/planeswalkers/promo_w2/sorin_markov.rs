//! `cards/sets/2009/src/zen/sorin_markov.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn sorin_markov() -> CardIndex {
    card_index("c151e8b7-4b28-4f03-8a81-9bf623f893d7")
}

#[test]
fn sorin_markov_drains_sets_life_to_ten_and_controls_target_players_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_270, forest())
        .battlefield(0, &[sorin_markov()])
        .battlefield(1, &[mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sorin = on_battlefield(&engine, p0, sorin_markov()).expect("Sorin deployed");

    // +2 deals 2 damage to any target and gains 2 life.
    activate(&mut engine, p0, sorin_markov(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, sorin, CounterKind::Loyalty), 6);
    assert_eq!(engine.state().players[0].life, 22);
    assert_eq!(engine.state().players[1].life, 18);

    // -3 sets target opponent's life total to 10.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, sorin_markov(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 10);

    // -7 lets you control target player during that player's next turn.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, sorin, 4);
    activate(&mut engine, p0, sorin_markov(), 2);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    pass_until(&mut engine, |e| {
        e.state().turn.active == p1 && matches!(e.state().turn.phase, Phase::FirstMain)
    });
    assert_eq!(engine.controlled_actor(p1), p0);
    let Pending::Priority { player, .. } = engine.pending().clone() else {
        panic!("expected Priority, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);

    // As controller of p1's turn, p0 makes p1 tap their Mountain and Bolt themselves.
    let p1_mtn = on_battlefield(&engine, p1, mountain()).expect("p1 Mountain");
    let p1_bolt = in_hand(&engine, p1, lightning_bolt()).expect("p1 Bolt");
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: p1_mtn })
        .unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: p1_bolt })
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 7);

    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(engine.controlled_actor(p1), p1);
}
