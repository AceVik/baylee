//! `cards/artifacts/.../woodweaver_s_puzzleknot.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn woodweaver_s_puzzleknot() -> CardIndex {
    card_index("3334b218-01e3-47a3-8a28-5cc2decbedea")
}

/// ETB and `{2}{G}`, Sacrifice each gain 3 life and grant `{E}{E}{E}`.
#[test]
fn woodweaver_s_puzzleknot_gains_three_life_and_three_energy_twice() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest(), forest()])
        .hand(0, &[woodweaver_s_puzzleknot()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Cast Woodweaver's Puzzleknot ({2}) -> +3 life (23) and +3 {E}.
    let two_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| two_lands.contains(&id));
    cast_with_floating(&mut engine, p0, woodweaver_s_puzzleknot());
    pass_until(&mut engine, stack_is_empty);

    let knot = on_battlefield(&engine, p0, woodweaver_s_puzzleknot()).expect("Knot on board");
    assert_eq!(engine.state().players[0].life, 23);
    assert_eq!(engine.state().players[0].energy, 3);

    // 2. Activate {2}{G}, Sacrifice -> +3 life (26) and +3 {E} (6 total).
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, woodweaver_s_puzzleknot(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(knot).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().players[0].life, 26);
    assert_eq!(engine.state().players[0].energy, 6);
}
