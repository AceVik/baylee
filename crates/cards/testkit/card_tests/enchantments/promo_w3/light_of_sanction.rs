//! `cards/2005/src/rav/light_of_sanction.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn light_of_sanction() -> CardIndex {
    card_index("c34cf404-729d-46ef-8661-1095e5581766")
}

/// `Light of Sanction` ({1}{W}{W}, Enchantment):
/// Prevents all damage your sources would deal to creatures you control,
/// while opponent damage to your creatures and your damage to enemy creatures
/// or yourself proceed normally.
#[test]
fn light_of_sanction_prevents_self_inflicted_creature_damage_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[light_of_sanction(), grizzly_bears(), mountain(), mountain()],
        )
        .battlefield(1, &[grizzly_bears(), mountain()])
        .hand(0, &[lightning_bolt(), shock()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let p1_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let mtns = all_on_battlefield(&engine, p0, mountain());

    // Own Lightning Bolt targeting P0's Grizzly Bears is completely prevented!
    tap_mana_where(&mut engine, p0, |id| id == mtns[0]);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p0_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());

    // Own Shock targeting P1's Grizzly Bears kills it cleanly.
    tap_mana_where(&mut engine, p0, |id| id == mtns[1]);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());

    // Opponent's Lightning Bolt targeting P0's Grizzly Bears still kills it.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![p0_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
}
