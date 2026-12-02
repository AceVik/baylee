//! `cards/2005/src/bok/mark_of_sakiko.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mark_of_sakiko() -> CardIndex {
    card_index("18a98d44-54ee-4d6d-ab32-27e294ac8995")
}

/// `Mark of Sakiko` ({1}{G}, Enchantment — Aura):
/// Whenever enchanted creature deals combat damage to a player, adds that much
/// `{G}` which stays in the mana pool across step/phase changes until cleanup.
#[test]
fn mark_of_sakiko_adds_green_mana_retained_until_end_of_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), grizzly_bears()])
        .hand(0, &[mark_of_sakiko(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p0, mark_of_sakiko());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    // Combat damage trigger added {G}{G} and kept it across Combat -> SecondMain!
    assert_eq!(life_of(&engine, p1), 18);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        2
    );

    // Spend retained {G}{G} in SecondMain without tapping any lands.
    cast_with_floating(&mut engine, p0, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(all_on_battlefield(&engine, p0, grizzly_bears()).len(), 2);
}
