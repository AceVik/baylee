//! `cards/creatures/mv_3/chandra_s_phoenix.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;
use baylee_engine::event::Cause;

fn put_in_graveyard(
    engine: &mut Engine<RegistryLookup>,
    owner: PlayerId,
    card: CardIndex,
) -> ObjectId {
    let obj = in_hand(engine, owner, card).expect("card starts in hand");
    engine
        .dev_state_mut(owner)
        .unwrap()
        .move_object(
            obj,
            ZoneLocation::Graveyard(owner),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    obj
}

/// C60: Chandra's Phoenix in graveyard triggers when a red instant
/// (Lightning Bolt) or red sorcery (Skewer the Critics) you control deals
/// damage to an opponent, even though `finalize_spell` moves the spell from
/// `Zone::Stack` to `Zone::Graveyard` before triggers are collected
/// (`CR 603.2`, `CR 608.2n`).
#[test]
fn chandra_s_phoenix_returns_on_red_instant_and_sorcery_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .hand(
            0,
            &[
                index::CHANDRA_S_PHOENIX,
                lightning_bolt(),
                index::SKEWER_THE_CRITICS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Red instant (Lightning Bolt) deals damage to opponent -> returns Phoenix.
    let phoenix = put_in_graveyard(&mut engine, p0, index::CHANDRA_S_PHOENIX);
    let lands = lands_of(&engine, p0);
    tap_mana_where(&mut engine, p0, |id| id == lands[0]);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .expect("Bolt targets opponent");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().players[1].life,
        17,
        "Lightning Bolt dealt 3 damage to opponent"
    );
    assert!(
        in_hand(&engine, p0, index::CHANDRA_S_PHOENIX).is_some(),
        "Chandra's Phoenix returned to hand after red instant dealt damage to opponent"
    );
    assert!(in_graveyard(&engine, p0, index::CHANDRA_S_PHOENIX).is_none());

    // 2. Put Chandra's Phoenix back in graveyard and cast red sorcery (Skewer the Critics).
    let _ = put_in_graveyard(&mut engine, p0, index::CHANDRA_S_PHOENIX);
    tap_mana_where(&mut engine, p0, |id| lands[1..4].contains(&id));
    cast_with_floating(&mut engine, p0, index::SKEWER_THE_CRITICS);
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        engine.apply(p0, PlayerAction::ChooseMode(0)).unwrap();
    }
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .expect("Skewer the Critics targets opponent");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().players[1].life,
        14,
        "Skewer the Critics dealt 3 damage to opponent"
    );
    assert!(
        in_hand(&engine, p0, index::CHANDRA_S_PHOENIX).is_some(),
        "Chandra's Phoenix ({phoenix:?}) returned to hand after red sorcery dealt damage to opponent"
    );
}

/// C60: Chandra's Phoenix in graveyard triggers when a red planeswalker you
/// control deals damage to an opponent — both while the planeswalker remains on
/// the battlefield and when the planeswalker is destroyed in response before
/// its loyalty ability resolves.
#[test]
fn chandra_s_phoenix_returns_on_red_planeswalker_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[index::CHANDRA_THE_FIREBRAND])
        .hand(0, &[index::CHANDRA_S_PHOENIX])
        .battlefield(1, &[swamp(), swamp(), swamp()])
        .hand(1, &[index::HERO_S_DOWNFALL])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Chandra, the Firebrand +1 deals 1 damage to opponent while alive.
    let _ = put_in_graveyard(&mut engine, p0, index::CHANDRA_S_PHOENIX);
    activate(&mut engine, p0, index::CHANDRA_THE_FIREBRAND, 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .expect("Chandra +1 targets opponent");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[1].life, 19);
    assert!(
        in_hand(&engine, p0, index::CHANDRA_S_PHOENIX).is_some(),
        "Chandra's Phoenix returned after red planeswalker dealt damage to opponent"
    );

    // 2. Next turn: activate Chandra +1 targeting opponent, and opponent
    // destroys Chandra with Hero's Downfall in response before +1 resolves.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    let _ = put_in_graveyard(&mut engine, p0, index::CHANDRA_S_PHOENIX);
    let chandra =
        on_battlefield(&engine, p0, index::CHANDRA_THE_FIREBRAND).expect("Chandra still on BF");
    activate(&mut engine, p0, index::CHANDRA_THE_FIREBRAND, 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .expect("Chandra +1 targets opponent");
    // P0 passes priority so P1 can respond with Hero's Downfall.
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, index::HERO_S_DOWNFALL);
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![chandra],
                players: vec![],
            },
        )
        .expect("Hero's Downfall targets Chandra");
    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_graveyard(&engine, p0, index::CHANDRA_THE_FIREBRAND).is_some(),
        "Chandra was destroyed before her +1 resolved"
    );
    assert_eq!(engine.state().players[1].life, 18);
    assert!(
        in_hand(&engine, p0, index::CHANDRA_S_PHOENIX).is_some(),
        "Chandra's Phoenix still returns using Chandra's battlefield LKI"
    );
}

/// C60 negative cases: Chandra's Phoenix in graveyard does NOT trigger when
/// (1) a red creature you control deals combat damage to an opponent, or
/// (2) an opponent's red sorcery deals damage (to you OR to themselves).
#[test]
fn chandra_s_phoenix_ignores_red_creature_combat_damage_and_opponents_red_sorcery() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[raging_goblin()])
        .hand(0, &[index::CHANDRA_S_PHOENIX])
        .battlefield(1, &[mountain(); 6])
        .hand(1, &[index::SKEWER_THE_CRITICS, index::SKEWER_THE_CRITICS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let _ = put_in_graveyard(&mut engine, p0, index::CHANDRA_S_PHOENIX);
    let goblin = on_battlefield(&engine, p0, raging_goblin()).expect("Raging Goblin on BF");

    // 1. Red creature deals combat damage to opponent -> does NOT trigger Phoenix.
    let blocked = attack_and_collect_blocks(&mut engine, goblin, p1);
    assert!(blocked.is_empty(), "p1 has no blockers");
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::Ending);

    assert_eq!(
        engine.state().players[1].life,
        19,
        "Raging Goblin dealt 1 combat damage"
    );
    assert!(
        in_graveyard(&engine, p0, index::CHANDRA_S_PHOENIX).is_some(),
        "red creature combat damage must NOT trigger Chandra's Phoenix"
    );

    // 2. Opponent's red sorcery deals damage to P0 -> does NOT trigger P0's Phoenix.
    reach_their_main_phase(&mut engine, p1);
    let p1_lands = lands_of(&engine, p1);
    tap_mana_where(&mut engine, p1, |id| p1_lands[..3].contains(&id));
    cast_with_floating(&mut engine, p1, index::SKEWER_THE_CRITICS);
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        engine.apply(p1, PlayerAction::ChooseMode(0)).unwrap();
    }
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .expect("opponent targets P0");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[0].life, 17);
    assert!(
        in_graveyard(&engine, p0, index::CHANDRA_S_PHOENIX).is_some(),
        "opponent's red sorcery damaging you must NOT trigger Chandra's Phoenix"
    );

    // 3. Opponent's red sorcery deals damage to opponent themselves -> still
    // controlled by opponent, NOT by you, so must NOT trigger P0's Phoenix.
    tap_mana_where(&mut engine, p1, |id| p1_lands[3..6].contains(&id));
    cast_with_floating(&mut engine, p1, index::SKEWER_THE_CRITICS);
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        engine.apply(p1, PlayerAction::ChooseMode(0)).unwrap();
    }
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .expect("opponent targets themselves");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[1].life, 16);
    assert!(
        in_graveyard(&engine, p0, index::CHANDRA_S_PHOENIX).is_some(),
        "opponent's red sorcery damaging opponent must NOT trigger P0's Chandra's Phoenix"
    );
}
