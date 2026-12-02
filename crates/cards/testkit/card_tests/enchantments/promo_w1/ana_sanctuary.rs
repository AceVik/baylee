//! `cards/2001/src/apc/ana_sanctuary.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ana_sanctuary() -> CardIndex {
    card_index("51f17fe1-1cf7-4362-b9a2-8ec225d41b03")
}

/// `Ana Sanctuary` ({2}{G}, Enchantment):
/// Upkeep intervening-if: no blue or black permanent you control -> no trigger
/// (opponent's doesn't count); black only -> +1/+1 EOT; blue and black -> +5/+5 EOT.
#[test]
fn ana_sanctuary_checks_your_blue_and_black_permanents_at_upkeep() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[ana_sanctuary(), grizzly_bears(), swamp(), island()])
        .battlefield(1, &[baleful_strix()])
        .hand(0, &[festering_goblin(), baleful_strix()])
        .start();
    keep_mulligans(&mut engine);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();

    // Turn 1 upkeep: P0 has no blue or black permanent (P1's Strix ignored) -> no trigger, bears stays 2/2.
    reach_main_phase(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (2, 2));

    // Cast mono-black Festering Goblin.
    let my_swamp = on_battlefield(&engine, p0, swamp()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == my_swamp);
    cast_with_floating(&mut engine, p0, festering_goblin());
    pass_until(&mut engine, stack_is_empty);

    // Turn 2 upkeep: P0 controls black only -> target Grizzly Bears gets +1/+1 until EOT (3/3).
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0)
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    reach_main_phase(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (3, 3));

    // Cast blue-black Baleful Strix; on opponent's turn bears resets to 2/2.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, baleful_strix());
    pass_until(&mut engine, stack_is_empty);
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, bears), (2, 2));

    // Turn 3 upkeep: P0 controls both blue and black -> target Grizzly Bears gets +5/+5 until EOT (7/7).
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0)
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    reach_main_phase(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (7, 7));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, bears), (2, 2));
}
