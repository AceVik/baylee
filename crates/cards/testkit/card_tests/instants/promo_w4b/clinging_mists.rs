//! `Clinging Mists` — `{2}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn clinging_mists() -> CardIndex {
    card_index("9be48462-2ec0-4d28-9977-f0232e8a1333")
}

/// Oracle: "Prevent all combat damage that would be dealt this turn.
/// Fateful hour — If you have 5 or less life, tap all attacking creatures.
/// Those creatures don't untap during their controller's next untap step."
#[test]
fn clinging_mists_prevents_combat_damage_and_locks_attackers_at_five_or_less_life() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // At 6 life: prevents combat damage, but attackers untap normally on P1's next untap step.
    let mut engine_hi = Duel::new(SEED, forest())
        .life(0, 6)
        .hand(0, &[clinging_mists()])
        .battlefield(0, &[forest(), forest(), forest()])
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine_hi);
    reach_their_main_phase(&mut engine_hi, p1);
    let giant_hi = on_battlefield(&engine_hi, p1, index::HILL_GIANT).unwrap();
    pass_until(&mut engine_hi, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine_hi
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(giant_hi, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine_hi,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_from_hand(&mut engine_hi, p0, clinging_mists());
    pass_until(&mut engine_hi, stack_is_empty);
    pass_until(&mut engine_hi, |e| {
        e.state().turn.phase == Phase::SecondMain
    });
    assert_eq!(life_of(&engine_hi, p0), 6, "combat damage prevented");

    reach_their_main_phase(&mut engine_hi, p0);
    reach_their_main_phase(&mut engine_hi, p1);
    assert!(
        !is_tapped(&engine_hi, giant_hi),
        "above 5 life, attacker untaps normally"
    );

    // At 5 life (Fateful hour): combat damage prevented AND attacking creature stays tapped across next untap step.
    let mut engine_lo = Duel::new(SEED, forest())
        .life(0, 5)
        .hand(0, &[clinging_mists()])
        .battlefield(0, &[forest(), forest(), forest()])
        .battlefield(1, &[index::HILL_GIANT, index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine_lo);
    reach_their_main_phase(&mut engine_lo, p1);
    let giant_lo = on_battlefield(&engine_lo, p1, index::HILL_GIANT).unwrap();
    let bears_lo = on_battlefield(&engine_lo, p1, index::GRIZZLY_BEARS).unwrap();
    pass_until(&mut engine_lo, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine_lo
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(giant_lo, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine_lo,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_from_hand(&mut engine_lo, p0, clinging_mists());
    pass_until(&mut engine_lo, stack_is_empty);
    pass_until(&mut engine_lo, |e| {
        e.state().turn.phase == Phase::SecondMain
    });
    assert_eq!(life_of(&engine_lo, p0), 5);
    assert!(
        !is_tapped(&engine_lo, bears_lo),
        "non-attacker was not tapped"
    );

    reach_their_main_phase(&mut engine_lo, p0);
    reach_their_main_phase(&mut engine_lo, p1);
    assert!(
        is_tapped(&engine_lo, giant_lo),
        "Fateful hour keeps attacker tapped through P1's next untap step"
    );
}
