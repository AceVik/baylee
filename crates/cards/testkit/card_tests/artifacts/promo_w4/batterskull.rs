//! `cards/artifacts/.../batterskull.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn batterskull() -> CardIndex {
    card_index("d12e5ce0-5705-4c35-9a93-b883db52c80c")
}

/// Living weapon creates an attached 0/0 Phyrexian Germ made 4/4 vigilance
/// lifelink, and `{3}` bounces Batterskull back to its owner's hand.
#[test]
fn batterskull_living_weapon_buffs_lifelink_vigilance_and_bounces_itself() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .hand(0, &[batterskull()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Batterskull for {5}; Living weapon creates and attaches to a Germ.
    let cast_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(5).collect();
    tap_mana_where(&mut engine, p0, |id| cast_lands.contains(&id));
    cast_with_floating(&mut engine, p0, batterskull());
    pass_until(&mut engine, stack_is_empty);

    let skull = on_battlefield(&engine, p0, batterskull()).expect("Batterskull on board");
    let germ = tokens_of(&engine, p0)[0];
    assert_eq!(
        engine.state().object(skull).unwrap().attached_to,
        Some(germ)
    );
    assert_eq!(pt(&engine, germ), (4, 4));
    assert!(keywords(&engine, germ).contains(KeywordSet::VIGILANCE));
    assert!(keywords(&engine, germ).contains(KeywordSet::LIFELINK));

    // Next turn Germ loses summoning sickness and swings with vigilance + lifelink.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    let _ = attack_and_collect_blocks(&mut engine, germ, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert!(!is_tapped(&engine, germ));
    assert_eq!(engine.state().players[0].life, 24);
    assert_eq!(engine.state().players[1].life, 16);

    // Activate `{3}` bounce ability (index 4): Batterskull returns to hand, 0/0 Germ dies to SBA.
    let bounce_lands: Vec<ObjectId> = lands_of(&engine, p0)
        .into_iter()
        .filter(|&id| !is_tapped(&engine, id))
        .take(3)
        .collect();
    tap_mana_where(&mut engine, p0, |id| bounce_lands.contains(&id));
    activate(&mut engine, p0, batterskull(), 4);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_hand(&engine, p0, batterskull()).is_some());
    assert!(tokens_of(&engine, p0).is_empty());
}

/// Equip `{5}` attaches Batterskull to another creature you control.
#[test]
fn batterskull_equip_attaches_to_another_creature() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                batterskull(),
                gray_ogre(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let skull = on_battlefield(&engine, p0, batterskull()).expect("Batterskull on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, batterskull(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(skull).unwrap().attached_to,
        Some(ogre)
    );
    assert_eq!(pt(&engine, ogre), (6, 6));
}
