//! `cards/artifacts/.../deadlock_trap.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn deadlock_trap() -> CardIndex {
    card_index("726c911d-6543-4400-a8fa-b8a5c9f0c15d")
}

fn chandra_the_firebrand() -> CardIndex {
    card_index("536c1112-694f-42f8-a7b1-604389e54a95")
}

/// Enters tapped with `{E}{E}`, and `{T}`, Pay `{E}` taps target creature or
/// planeswalker and disables its activated abilities for the turn.
#[test]
fn deadlock_trap_enters_tapped_for_energy_and_locks_activated_abilities() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains()])
        .battlefield(1, &[chandra_the_firebrand()])
        .hand(0, &[deadlock_trap()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, deadlock_trap());
    pass_until(&mut engine, stack_is_empty);

    let trap = on_battlefield(&engine, p0, deadlock_trap()).expect("Trap on board");
    let chandra = on_battlefield(&engine, p1, chandra_the_firebrand()).expect("Chandra on board");
    assert!(is_tapped(&engine, trap));
    assert_eq!(engine.state().players[0].energy, 2);

    // Cycle to p1's upkeep and lock Chandra before she reaches her main phase.
    pass_until(&mut engine, |e| {
        e.state().turn.active == p1
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });

    activate(&mut engine, p0, deadlock_trap(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![chandra],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[0].energy, 1);
    assert!(is_tapped(&engine, chandra));
    reach_their_main_phase(&mut engine, p1);
    assert!(!ability_offered(&engine, chandra, 0));
}
