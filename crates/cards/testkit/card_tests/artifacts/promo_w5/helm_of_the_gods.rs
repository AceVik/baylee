//! `cards/artifacts/.../helm_of_the_gods.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn helm_of_the_gods() -> CardIndex {
    card_index("52804094-47b9-40b9-999d-7c050d220e63")
}

fn glorious_anthem() -> CardIndex {
    card_index("e3886fe8-9b76-4613-8891-4ec74657c087")
}

fn holy_strength() -> CardIndex {
    card_index("9357de36-f8be-4f49-b2c8-9fe9eaf82b07")
}

/// Equipped creature gets `+1/+1` for each enchantment you control, ignoring
/// enchantments controlled by opponents.
#[test]
fn helm_of_the_gods_counts_only_enchantments_you_control() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                helm_of_the_gods(),
                gray_ogre(),
                glorious_anthem(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[glorious_anthem()])
        .hand(0, &[holy_strength()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");

    // Equip {1}: Gray Ogre has 2/2 base + 1/1 Glorious Anthem + 1/1 Helm (1 enchantment you control) = 4/4.
    let one_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| one_land.contains(&id));
    activate(&mut engine, p0, helm_of_the_gods(), 0);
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

    assert_eq!(pt(&engine, ogre), (4, 4));

    // Enchant Ogre with Holy Strength (+1/+2): second enchantment adds +1/+1 more from Helm -> 6/7.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, holy_strength());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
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

    assert_eq!(pt(&engine, ogre), (6, 7));
}
