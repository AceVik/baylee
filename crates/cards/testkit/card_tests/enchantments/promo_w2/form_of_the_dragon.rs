//! `cards/2003/src/scg/form_of_the_dragon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn form_of_the_dragon() -> CardIndex {
    card_index("7b389f2b-fddc-46fb-85d5-4470565323f3")
}

/// `Form of the Dragon` ({4}{R}{R}{R}, Enchantment):
/// Upkeep deals 5 damage to any target, each end step sets your life total to
/// 5 (dropping from 20 or healing back from 1), and non-flying creatures
/// cannot attack you while flyers still can.
#[test]
fn form_of_the_dragon_burns_sets_life_to_five_and_bars_ground_attackers() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[form_of_the_dragon()])
        .battlefield(1, &[grizzly_bears(), serra_angel()])
        .start();
    keep_mulligans(&mut engine);

    // Turn 1 upkeep: deal 5 damage to P1 (20 -> 15).
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0),
    );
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
    assert_eq!(life_of(&engine, p1), 15);

    // Past P0's end step into P1's main phase: P0's life total was set to 5.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(life_of(&engine, p0), 5);

    // P1 combat: ground Grizzly Bears refused; flying Serra Angel attacks for 4 (5 -> 1).
    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareAttackers {
                    attackers: vec![(bears, Defender::Player(p0))],
                },
            )
            .is_err(),
        "creatures without flying can't attack Form of the Dragon's controller"
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(angel, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(life_of(&engine, p0), 1);

    // P1's end step sets P0's life total back to 5! (P0 turn 2 upkeep handles target then enters Main).
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0),
    );
    assert_eq!(
        life_of(&engine, p0),
        5,
        "end step reset P0 from 1 back to 5"
    );
}
