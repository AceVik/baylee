//! `cards/2004/src/chk/cage_of_hands.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cage_of_hands() -> CardIndex {
    card_index("18ffd8ad-1556-450d-8bc1-8103a3d0404e")
}

/// `Cage of Hands` ({2}{W}, Enchantment — Aura):
/// Prevents enchanted creature from attacking or blocking; `{1}{W}` returns the
/// Aura to hand and restores combat eligibility.
#[test]
fn cage_of_hands_locks_combat_and_bounces_itself_to_restore_it() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), plains(), plains()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[cage_of_hands()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let plains_ids = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| {
        id == plains_ids[0] || id == plains_ids[1] || id == plains_ids[2]
    });
    cast_with_floating(&mut engine, p0, cage_of_hands());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(keywords(&engine, bears).contains(KeywordSet::CANT_ATTACK));
    assert!(keywords(&engine, bears).contains(KeywordSet::CANT_BLOCK));

    // P1's combat has no legal attackers (auto-skips ChooseAttackers).
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p0), 20);

    // Bounce Cage of Hands with {1}{W} -> returns to hand and Bears attacks on P1's turn.
    let plains_ids = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| {
        id == plains_ids[0] || id == plains_ids[1]
    });
    activate(&mut engine, p0, cage_of_hands(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, cage_of_hands()).is_some());
    assert!(!keywords(&engine, bears).contains(KeywordSet::CANT_ATTACK));

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p0))],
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
    assert_eq!(life_of(&engine, p0), 18);
}
