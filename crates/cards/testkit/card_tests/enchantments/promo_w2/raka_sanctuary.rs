//! `cards/2001/src/apc/raka_sanctuary.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn raka_sanctuary() -> CardIndex {
    card_index("0b085c90-95df-4823-ba67-9eb398b1ec94")
}

fn watchwolf() -> CardIndex {
    card_index("a35c2e20-eb90-4132-b65f-be1fcb569819")
}

fn aim_raka_at(engine: &mut Engine<RegistryLookup>, p0: PlayerId, target: ObjectId) {
    pass_until(engine, |e| {
        e.state().turn.active == p0
            && matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0)
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(engine, stack_is_empty);
}

/// `Raka Sanctuary` ({2}{R}, Enchantment):
/// Upkeep intervening-if: no white or blue permanent you control -> no trigger
/// (opponent's ignored); white only -> 1 dmg to target creature; white and
/// blue -> 3 dmg instead.
#[test]
fn raka_sanctuary_scales_upkeep_creature_damage_by_white_and_blue_permanents() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[raka_sanctuary(), plains(), plains(), island(), swamp()],
        )
        .battlefield(
            1,
            &[grizzly_bears(), watchwolf(), baleful_strix(), serra_angel()],
        )
        .hand(0, &[serra_zealot(), baleful_strix()])
        .start();
    keep_mulligans(&mut engine);

    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let wolf = on_battlefield(&engine, p1, watchwolf()).unwrap();

    // Turn 1 upkeep: no white or blue permanent you control (P1's ignored) -> no damage.
    reach_main_phase(&mut engine, p0);
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_some());

    // Cast white Serra Zealot -> Turn 2 upkeep deals 1 damage to Grizzly Bears (2/2 lives).
    let plains_ids = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| id == plains_ids[0]);
    cast_with_floating(&mut engine, p0, serra_zealot());
    pass_until(&mut engine, stack_is_empty);

    aim_raka_at(&mut engine, p0, bears);
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_some());

    // Cast blue-black Baleful Strix -> Turn 3 upkeep controls white and blue -> 3 dmg kills 3/3 Watchwolf.
    reach_main_phase(&mut engine, p0);
    let my_island = on_battlefield(&engine, p0, island()).unwrap();
    let my_swamp = on_battlefield(&engine, p0, swamp()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == my_island || id == my_swamp);
    cast_with_floating(&mut engine, p0, baleful_strix());
    pass_until(&mut engine, stack_is_empty);

    aim_raka_at(&mut engine, p0, wolf);
    assert!(in_graveyard(&engine, p1, watchwolf()).is_some());
}
