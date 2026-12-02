//! `cards/2001/src/apc/necra_sanctuary.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn necra_sanctuary() -> CardIndex {
    card_index("2586a59d-8501-4c22-9d69-f4bf91de7024")
}

fn watchwolf() -> CardIndex {
    card_index("a35c2e20-eb90-4132-b65f-be1fcb569819")
}

/// `Necra Sanctuary` ({2}{B}, Enchantment):
/// Upkeep intervening-if: no green or white permanent you control -> no life
/// loss (opponent's ignored); green only -> 1 life lost; green and white -> 3.
#[test]
fn necra_sanctuary_scales_upkeep_life_loss_by_green_and_white_permanents() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[necra_sanctuary(), forest(), plains()])
        .battlefield(1, &[watchwolf()])
        .hand(0, &[llanowar_elves(), watchwolf()])
        .start();
    keep_mulligans(&mut engine);

    // Turn 1 upkeep: no green or white permanent you control -> P1 stays 20.
    reach_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p1), 20);

    // Cast mono-green Llanowar Elves -> Turn 2 upkeep targets P1 for 1 life loss (20 -> 19).
    let my_forest = on_battlefield(&engine, p0, forest()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == my_forest);
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);

    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0)
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    reach_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p1), 19);

    // Cast green-white Watchwolf -> Turn 3 upkeep targets P1 for 3 life loss (19 -> 16).
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, watchwolf());
    pass_until(&mut engine, stack_is_empty);

    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0)
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    reach_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p1), 16);
}
