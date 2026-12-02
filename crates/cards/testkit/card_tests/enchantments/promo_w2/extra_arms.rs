//! `cards/2003/src/scg/extra_arms.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn extra_arms() -> CardIndex {
    card_index("1470f614-88eb-4d3c-bc4f-270dfb512b6c")
}

/// `Extra Arms` ({4}{R}, Enchantment — Aura):
/// Whenever enchanted creature attacks, it deals 2 damage to any target
/// (tested burning a blocker off the board and dealing 2 to opponent).
#[test]
fn extra_arms_enchanted_attacker_deals_two_damage_to_any_target() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[extra_arms()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let my_bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let their_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();

    cast_from_hand(&mut engine, p0, extra_arms());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![my_bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Attack with enchanted Bears -> trigger targets opponent's 2/2 Bears and kills it before blockers.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(my_bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![their_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert_eq!(life_of(&engine, p1), 18);

    // Second attack targeting player P1: 2 trigger damage + 2 combat damage (18 -> 14).
    reach_their_main_phase(&mut engine, p0);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(my_bears, Defender::Player(p1))],
            },
        )
        .unwrap();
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
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(life_of(&engine, p1), 14);
}
