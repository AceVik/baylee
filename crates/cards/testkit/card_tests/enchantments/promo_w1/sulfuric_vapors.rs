//! `cards/1999/src/uds/sulfuric_vapors.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sulfuric_vapors() -> CardIndex {
    card_index("40b14aaa-f29e-4e84-9bdc-bc2ac9762ce9")
}

fn watchwolf() -> CardIndex {
    card_index("a35c2e20-eb90-4132-b65f-be1fcb569819")
}

fn hornet_sting() -> CardIndex {
    card_index("25edeff3-7727-4b80-9459-2bb6b8587fb9")
}

/// `Sulfuric Vapors` ({3}{R}, Enchantment):
/// Red spells deal +1 damage to permanents and players (`Shock` kills a 3/3
/// `Watchwolf`, `Lightning Bolt` deals 4 to a player), while a red permanent
/// ability (`Orcish Artillery`) or red combat damage is unaffected.
#[test]
fn sulfuric_vapors_adds_one_to_red_spells_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                sulfuric_vapors(),
                mountain(),
                mountain(),
                orcish_artillery(),
                gray_ogre(),
            ],
        )
        .battlefield(1, &[watchwolf()])
        .hand(0, &[shock(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wolf = on_battlefield(&engine, p1, watchwolf()).unwrap();
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let mountains = all_on_battlefield(&engine, p0, mountain());

    // Shock (2 + 1 = 3) kills 3/3 Watchwolf.
    tap_mana_where(&mut engine, p0, |id| id == mountains[0]);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![wolf],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, watchwolf()).is_some());

    // Lightning Bolt (3 + 1 = 4) drops P1 from 20 to 16.
    tap_mana_where(&mut engine, p0, |id| id == mountains[1]);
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
    assert_eq!(life_of(&engine, p1), 16);

    // Orcish Artillery's activated ability (red non-spell) deals 2 to P1 (14) and 3 to P0 (17).
    activate(&mut engine, p0, orcish_artillery(), 0);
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
    assert_eq!(life_of(&engine, p0), 17);

    // Gray Ogre's combat damage (red non-spell) deals 2 (14 -> 12).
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
}

/// Non-red spells (`Hornet Sting`) do not gain +1 damage from `Sulfuric Vapors`.
#[test]
fn sulfuric_vapors_leaves_nonred_spell_damage_unchanged() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[sulfuric_vapors(), forest()])
        .hand(0, &[hornet_sting()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, hornet_sting());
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
    assert_eq!(life_of(&engine, p1), 19);
}
