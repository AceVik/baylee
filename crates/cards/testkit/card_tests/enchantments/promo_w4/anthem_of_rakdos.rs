//! Behavioral test for `cards/enchantments/mv_5/anthem_of_rakdos.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn anthem_of_rakdos() -> CardIndex {
    card_index("aba0f637-2d8d-43df-9002-08541ab42944")
}

#[test]
fn anthem_of_rakdos_pumps_attackers_hurts_you_and_doubles_damage_when_hellbent() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[anthem_of_rakdos(), grizzly_bears(), mountain()])
        .hand(0, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    // 1. Not hellbent (1 card in hand): attacking Bear gets +2/+0 -> 4 damage to P1, 1 to P0.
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
        e.state().turn.phase == Phase::PostCombatMain
    });
    assert_eq!(life_of(&engine, p1), 16, "4/2 Bears dealt 4 combat damage");
    assert_eq!(life_of(&engine, p0), 19, "Anthem dealt 1 damage to P0");

    // Empty hand with Shock ({R}) on P1; hand hits 0 while Shock resolves -> doubled to 4.
    cast_from_hand(&mut engine, p0, shock());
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
    assert_eq!(hand_count(&engine, p0), 0, "P0 is now hellbent");
    assert_eq!(
        life_of(&engine, p1),
        12,
        "Hellbent Shock dealt 2 * 2 = 4 damage"
    );

    // 2. While hellbent (after drawing and playing/discarding? Empty again via skipping Turn 3 draw
    // by asserting combat on Turn 3 ONLY? Wait: P0 draws on Turn 3, so P0 needs to cast Shock OR
    // play the drawn land so hand returns to 0 before Turn 3 combat!).
    next_turn_main(&mut engine, p0);
    if hand_count(&engine, p0) > 0 {
        let drawn = engine.state().zones.list(ZoneLocation::Hand(p0))[0];
        engine
            .apply(p0, PlayerAction::PlayLand { card: drawn })
            .unwrap();
    }
    assert_eq!(
        hand_count(&engine, p0),
        0,
        "hellbent restored before combat"
    );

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
        e.state().turn.phase == Phase::PostCombatMain
    });
    assert_eq!(
        life_of(&engine, p0),
        17,
        "Hellbent Anthem dealt 1 * 2 = 2 damage to P0"
    );
    assert_eq!(
        life_of(&engine, p1),
        4,
        "Hellbent 4/2 Bears dealt 4 * 2 = 8 damage to P1"
    );
}
