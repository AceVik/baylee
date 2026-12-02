//! `cards/artifacts/.../ballista_charger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ballista_charger() -> CardIndex {
    card_index("b4862430-e3d3-4f29-90ca-50141e36e2f1")
}

/// Crew 3 turns Ballista Charger into a 6/6 artifact creature whose attack
/// trigger deals 1 damage to any target before blockers are declared.
#[test]
fn ballista_charger_crews_three_and_pings_any_target_on_attack() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[ballista_charger(), hill_giant()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let charger = on_battlefield(&engine, p0, ballista_charger()).expect("Charger on board");
    let giant = on_battlefield(&engine, p0, hill_giant()).expect("Hill Giant on board");
    let opp_elf = on_battlefield(&engine, p1, llanowar_elves()).expect("p1 Elves on board");

    activate(&mut engine, p0, ballista_charger(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, charger), (6, 6));

    // Attack: trigger kills p1's Llanowar Elves before blockers.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(charger, Defender::Player(p1))],
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_elf],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert_eq!(
        engine.state().object(opp_elf).unwrap().zone,
        Zone::Graveyard
    );
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(engine.state().players[1].life, 14);
}
