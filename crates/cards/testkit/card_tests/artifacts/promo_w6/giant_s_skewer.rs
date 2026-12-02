//! Giant's Skewer behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn giant_s_skewer() -> CardIndex {
    card_index("aaa8377e-21de-4c63-a26a-c25d986a272d")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn giants_skewer_boosts_equipped_and_creates_food_on_creature_combat_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                giant_s_skewer(),
                benalish_hero(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");
    let giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    let equip_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(3).collect();
    tap_mana_where(&mut engine, p0, |id| equip_lands.contains(&id));
    activate(&mut engine, p0, giant_s_skewer(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero],
                players: Vec::new(),
            },
        )
        .expect("equip Hero");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, hero), (3, 2));

    let _ = attack_and_collect_blocks(&mut engine, hero, p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(giant, hero)],
            },
        )
        .expect("block with Hill Giant");
    pass_until(&mut engine, stack_is_empty);

    let foods = tokens_of(&engine, p0);
    assert_eq!(
        foods.len(),
        1,
        "one Food token created on combat damage to creature"
    );
    let food = foods[0];
    assert!(
        engine
            .state()
            .object(food)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::artifact::FOOD)
    );

    // Sacrifice the Food token in postcombat main phase for 3 life.
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });
    let rest_lands: Vec<ObjectId> = lands_of(&engine, p0)
        .into_iter()
        .filter(|id| !is_tapped(&engine, *id))
        .take(2)
        .collect();
    tap_mana_where(&mut engine, p0, |id| rest_lands.contains(&id));
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: food,
                ability_index: 0,
            },
        )
        .expect("activate Food");
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 23);
}
