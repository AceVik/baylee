//! `cards/2000/src/pcy/divine_presence.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn divine_presence() -> CardIndex {
    card_index("ff9a5529-83bd-46a8-b20b-235a5fd26d93")
}

/// `Divine Presence` ({2}{W}, Enchantment):
/// Replaces 4 or more damage to a player with 3, while leaving 3 or less
/// (`Lightning Bolt`, `Shock`) untouched.
#[test]
fn divine_presence_caps_four_or_more_damage_at_three_to_players() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[divine_presence(), mountain(), mountain(), serra_angel()],
        )
        .hand(0, &[lightning_bolt(), shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let angel = on_battlefield(&engine, p0, serra_angel()).unwrap();
    let mountains = all_on_battlefield(&engine, p0, mountain());

    // 4/4 Serra Angel attacks unblocked -> 4 replaced with 3 (20 -> 17).
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(angel, Defender::Player(p1))],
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
    assert_eq!(life_of(&engine, p1), 17);

    // 3 and 2 damage spells stay below the 4-damage threshold (17 -> 14 -> 12).
    tap_mana_where(&mut engine, p0, |id| id == mountains[0]);
    cast_with_floating(&mut engine, p0, lightning_bolt());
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
    assert_eq!(life_of(&engine, p1), 14);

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
    assert_eq!(life_of(&engine, p1), 12);
}

/// Replaces 4 or more damage to a creature with 3: a 4/5 `Earth Elemental`
/// blocking/attacking a 4/4 `Serra Angel` leaves both alive at 3 damage each.
#[test]
fn divine_presence_caps_four_or_more_damage_at_three_to_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[divine_presence(), serra_angel()])
        .battlefield(1, &[earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let angel = on_battlefield(&engine, p0, serra_angel()).unwrap();
    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(elemental, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(angel, elemental)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert!(on_battlefield(&engine, p0, serra_angel()).is_some());
    assert!(on_battlefield(&engine, p1, earth_elemental()).is_some());
}
