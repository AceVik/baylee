//! `cards/artifacts/.../gonti_s_aether_heart.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn gonti_s_aether_heart() -> CardIndex {
    card_index("69428825-3c40-486d-b051-14e97a598ce6")
}

/// Gives `{E}{E}` on ETB and whenever another artifact you control enters
/// (ignoring opponents' artifacts), and exiles with `{E}*8` for an extra turn.
#[test]
fn gonti_s_aether_heart_charges_on_your_artifacts_and_takes_extra_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[plains(), plains(), plains(), plains(), plains(), plains()],
        )
        .hand(
            0,
            &[
                gonti_s_aether_heart(),
                ornithopter(),
                ornithopter(),
                ornithopter(),
            ],
        )
        .hand(1, &[ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Cast Heart ({6}) -> ETB gives +2 {E} (only 2, not 4).
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, gonti_s_aether_heart());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].energy, 2);

    // 2. Cast 3 Ornithopters ({0}) -> +6 {E} (8 total).
    for _ in 0..3 {
        cast_with_floating(&mut engine, p0, ornithopter());
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(engine.state().players[0].energy, 8);

    // 3. Opponent's Ornithopter does NOT grant p0 energy; cycle back to p0 turn first.
    let heart = on_battlefield(&engine, p0, gonti_s_aether_heart()).expect("Heart on board");
    activate(&mut engine, p0, gonti_s_aether_heart(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(heart).unwrap().zone, Zone::Exile);
    assert_eq!(engine.state().players[0].energy, 0);

    // Next main phase must belong to p0 (extra turn before p1 acts!).
    let next_turn_before = engine.state().turn.number;
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(engine.state().turn.number, next_turn_before + 1);

    // On p1's subsequent turn, p1 casts Ornithopter and gives p0 no energy.
    reach_their_main_phase(&mut engine, p1);
    cast_with_floating(&mut engine, p1, ornithopter());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].energy, 0);
}
