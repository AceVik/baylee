//! `cards/artifacts/.../sickleslicer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sickleslicer() -> CardIndex {
    card_index("7a004a4b-b53b-4b8e-86f5-528c1082e146")
}

/// Living weapon creates an attached 0/0 Germ buffed by `+2/+2` to 2/2, and
/// Equip `{4}` moves Sickleslicer onto another creature (letting the 0/0 Germ die).
#[test]
fn sickleslicer_living_weapon_buffs_germ_and_equips_to_another_creature() {
    let p0 = PlayerId::new(0);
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
            ],
        )
        .hand(0, &[sickleslicer()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Sickleslicer ({3}).
    let cast_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(3).collect();
    tap_mana_where(&mut engine, p0, |id| cast_lands.contains(&id));
    cast_with_floating(&mut engine, p0, sickleslicer());
    pass_until(&mut engine, stack_is_empty);

    let slicer = on_battlefield(&engine, p0, sickleslicer()).expect("Sickleslicer on board");
    let germ = tokens_of(&engine, p0)[0];
    assert_eq!(
        engine.state().object(slicer).unwrap().attached_to,
        Some(germ)
    );
    assert_eq!(pt(&engine, germ), (2, 2));

    // Equip {4} onto Gray Ogre -> 4/4, 0/0 Germ dies.
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, sickleslicer(), 1);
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
        engine.state().object(slicer).unwrap().attached_to,
        Some(ogre)
    );
    assert_eq!(pt(&engine, ogre), (4, 4));
    assert!(tokens_of(&engine, p0).is_empty());
}
