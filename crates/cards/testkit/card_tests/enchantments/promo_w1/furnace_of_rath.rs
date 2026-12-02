//! `cards/1997/src/tmp/furnace_of_rath.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn furnace_of_rath() -> CardIndex {
    card_index("68715465-6cf9-4006-87e9-31f227fe9ed3")
}

/// `Furnace of Rath` ({1}{R}{R}{R}, Enchantment):
/// Doubles damage dealt by any source to any permanent or player (combat and
/// noncombat spells alike, for both players).
#[test]
fn furnace_of_rath_doubles_combat_and_spell_damage_for_both_players() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[furnace_of_rath(), mountain(), mountain(), gray_ogre()])
        .battlefield(1, &[earth_elemental(), grizzly_bears()])
        .hand(0, &[lightning_bolt(), shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let mountains = all_on_battlefield(&engine, p0, mountain());

    // Lightning Bolt (3 dmg) -> 6 damage kills 4/5 Earth Elemental.
    tap_mana_where(&mut engine, p0, |id| id == mountains[0]);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elemental],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, earth_elemental()).is_some());

    // Shock (2 dmg) -> 4 damage to P1 (20 -> 16).
    tap_mana_where(&mut engine, p0, |id| id == mountains[1]);
    cast_with_floating(&mut engine, p0, shock());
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
    assert_eq!(life_of(&engine, p1), 16);

    // Combat: P0 attacks unblocked with 2/2 Gray Ogre -> 4 damage to P1 (16 -> 12).
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(ogre, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(life_of(&engine, p1), 12);

    // P1's turn: P1 attacks unblocked with 2/2 Grizzly Bears -> doubled symmetrically to 4 (20 -> 16).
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
    assert_eq!(life_of(&engine, p0), 16);
}
