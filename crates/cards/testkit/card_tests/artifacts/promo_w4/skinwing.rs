//! `cards/artifacts/.../skinwing.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn skinwing() -> CardIndex {
    card_index("100c877d-4cce-4b96-8f21-a4f8a43e7d84")
}

/// Living weapon creates an attached 0/0 Germ boosted to 2/2 flying, and Equip
/// `{6}` moves both `+2/+2` and flying to another creature.
#[test]
fn skinwing_living_weapon_grants_buff_and_flying_and_equips() {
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
            ],
        )
        .hand(0, &[skinwing()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let four_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(4).collect();
    tap_mana_where(&mut engine, p0, |id| four_lands.contains(&id));
    cast_with_floating(&mut engine, p0, skinwing());
    pass_until(&mut engine, stack_is_empty);

    let wing = on_battlefield(&engine, p0, skinwing()).expect("Skinwing on board");
    let germ = tokens_of(&engine, p0)[0];
    assert_eq!(engine.state().object(wing).unwrap().attached_to, Some(germ));
    assert_eq!(pt(&engine, germ), (2, 2));
    assert!(keywords(&engine, germ).contains(KeywordSet::FLYING));

    // Untap on next turn and Equip {6} onto Gray Ogre -> 4/4 flying, Germ dies.
    assert!(walk_to_own_main(&mut engine, PlayerId::new(1)));
    assert!(walk_to_own_main(&mut engine, p0));
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, skinwing(), 1);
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

    assert_eq!(engine.state().object(wing).unwrap().attached_to, Some(ogre));
    assert_eq!(pt(&engine, ogre), (4, 4));
    assert!(keywords(&engine, ogre).contains(KeywordSet::FLYING));
    assert!(tokens_of(&engine, p0).is_empty());
}
