//! `cards/artifacts/.../necropouncer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn necropouncer() -> CardIndex {
    card_index("9e33b295-fab8-42c7-be43-baf9c17d063f")
}

/// Living weapon creates an attached 0/0 Germ buffed to 3/1 with haste so it
/// can attack immediately on entry, and Equip `{2}` moves the boost & haste.
#[test]
fn necropouncer_living_weapon_attacks_with_haste_immediately_and_equips() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                gray_ogre(),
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
        .hand(0, &[necropouncer()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Necropouncer ({6}); Living weapon creates a 3/1 haste Germ.
    let cast_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(6).collect();
    tap_mana_where(&mut engine, p0, |id| cast_lands.contains(&id));
    cast_with_floating(&mut engine, p0, necropouncer());
    pass_until(&mut engine, stack_is_empty);

    let pouncer = on_battlefield(&engine, p0, necropouncer()).expect("Necropouncer on board");
    let germ = tokens_of(&engine, p0)[0];
    assert_eq!(
        engine.state().object(pouncer).unwrap().attached_to,
        Some(germ)
    );
    assert_eq!(pt(&engine, germ), (3, 1));
    assert!(keywords(&engine, germ).contains(KeywordSet::HASTE));

    // Haste lets the brand-new Germ attack the same turn it was created.
    let _ = attack_and_collect_blocks(&mut engine, germ, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, 17);

    // Equip {2} moves Necropouncer onto Gray Ogre -> 5/3 haste, Germ dies as 0/0.
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, necropouncer(), 1);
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
        engine.state().object(pouncer).unwrap().attached_to,
        Some(ogre)
    );
    assert_eq!(pt(&engine, ogre), (5, 3));
    assert!(keywords(&engine, ogre).contains(KeywordSet::HASTE));
    assert!(tokens_of(&engine, p0).is_empty());
}
