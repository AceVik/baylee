//! `cards/artifacts/.../armory_of_iroas.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn armory_of_iroas() -> CardIndex {
    card_index("7ac1aab0-9d2d-4fb7-b0bb-0af3e6d665db")
}

/// Equipping a creature adds a `+1/+1` counter each time that creature attacks.
#[test]
fn armory_of_iroas_puts_plus_one_counter_on_equipped_attacker_each_attack() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[armory_of_iroas(), gray_ogre(), plains(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let armory = on_battlefield(&engine, p0, armory_of_iroas()).expect("Armory on board");

    // Equip {2}.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, armory_of_iroas(), 0);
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
        engine.state().object(armory).unwrap().attached_to,
        Some(ogre)
    );

    // Attack: trigger resolves before blockers and adds a +1/+1 counter.
    let blocks = attack_and_collect_blocks(&mut engine, ogre, p1);
    assert!(blocks.is_empty());
    assert_eq!(counters_on(&engine, ogre, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, ogre), (3, 3));

    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(engine.state().players[1].life, 17);

    // Second attack adds a second +1/+1 counter.
    assert!(walk_to_own_main(&mut engine, p0));
    let _ = attack_and_collect_blocks(&mut engine, ogre, p1);
    assert_eq!(counters_on(&engine, ogre, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, ogre), (4, 4));
}
