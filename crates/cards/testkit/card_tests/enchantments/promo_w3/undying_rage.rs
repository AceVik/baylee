//! `cards/2005/src/psal/undying_rage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn undying_rage() -> CardIndex {
    card_index("622d783d-4201-4769-8a0f-442b358d8bf1")
}

/// `Undying Rage` ({2}{R}, Enchantment — Aura):
/// Grants `+2/+2` and can't block, and returns from graveyard to owner's hand
/// when put into a graveyard from the battlefield.
#[test]
fn undying_rage_buffs_prevents_blocking_and_returns_on_death() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), grizzly_bears()])
        .battlefield(1, &[grizzly_bears(), forest(), forest()])
        .hand(0, &[undying_rage()])
        .hand(1, &[naturalize()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let p1_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p0, undying_rage());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, p0_bears), (4, 4));
    assert!(keywords(&engine, p0_bears).contains(KeywordSet::CANT_BLOCK));

    // On P1's turn, P1 attacks with Bears -> P0 cannot block with p0_bears!
    reach_their_main_phase(&mut engine, p1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(p1_bears, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p0),
    );
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(p0_bears, p1_bears)],
                },
            )
            .is_err()
    );
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    // Naturalize destroys Undying Rage -> returns from graveyard to P0's hand.
    let rage = on_battlefield(&engine, p0, undying_rage()).unwrap();
    cast_from_hand(&mut engine, p1, naturalize());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![rage],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, undying_rage()).is_some());
    assert_eq!(pt(&engine, p0_bears), (2, 2));
}
