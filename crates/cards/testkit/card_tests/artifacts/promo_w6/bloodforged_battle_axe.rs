//! Bloodforged Battle-Axe behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn bloodforged_battle_axe() -> CardIndex {
    card_index("81a7f559-5edd-47ec-91f7-51e5ee998ed0")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn bloodforged_battle_axe_grants_power_and_clones_on_combat_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                bloodforged_battle_axe(),
                benalish_hero(),
                llanowar_elves(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let axe = on_battlefield(&engine, p0, bloodforged_battle_axe()).expect("Axe on board");
    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");
    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("Elves on board");

    let lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| lands.contains(&id));
    activate(&mut engine, p0, bloodforged_battle_axe(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero],
                players: Vec::new(),
            },
        )
        .expect("equip hero");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(axe).unwrap().attached_to, Some(hero));
    assert_eq!(pt(&engine, hero), (3, 1));

    let _ = attack_and_collect_blocks(&mut engine, hero, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .expect("no blockers");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().players[1].life,
        17,
        "equipped Hero dealt 3 combat damage"
    );
    let copies = tokens_of(&engine, p0);
    assert_eq!(
        copies.len(),
        1,
        "one token copy of Bloodforged Battle-Axe created"
    );
    let copy_id = copies[0];
    assert!(types(&engine, copy_id).contains(TypeSet::ARTIFACT));
    assert!(
        engine
            .state()
            .object(copy_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::artifact::EQUIPMENT)
    );

    // Equip the token copy onto Llanowar Elves in postcombat main phase.
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });
    assert!(ability_offered(&engine, copy_id, 0));
    let remaining_lands: Vec<ObjectId> = lands_of(&engine, p0)
        .into_iter()
        .filter(|id| !is_tapped(&engine, *id))
        .take(2)
        .collect();
    tap_mana_where(&mut engine, p0, |id| remaining_lands.contains(&id));
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: copy_id,
                ability_index: 0,
            },
        )
        .expect("activate Equip on copy");
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elf],
                players: Vec::new(),
            },
        )
        .expect("equip elf with copy");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(copy_id).unwrap().attached_to,
        Some(elf)
    );
    assert_eq!(pt(&engine, elf), (3, 1));
}
