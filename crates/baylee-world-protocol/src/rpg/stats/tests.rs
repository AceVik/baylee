use super::*;
use crate::{Appearance, Character, Item, People, Rarity, rpg::Progress};
use serde_json::json;
use uuid::Uuid;

fn legacy_hero() -> Character {
    // The pre-progression record has no XP, life, attributes or talent fields.
    serde_json::from_value(json!({
        "id": Uuid::now_v7(), "revision": 1, "appearance": Appearance::default(),
        "starter": 0, "zone": "Town", "at": { "x": 0, "z": 0 },
        "gold": 12, "inventory": ["Band"], "equipped": [],
        "completed": [], "active": null, "won": false, "earned": false, "victories": 0
    }))
    .unwrap()
}

#[test]
fn each_ancestry_starts_with_two_equal_budgets_and_one_of_each_per_advance() {
    let mut total_life = 0_u8;
    for people in People::PLAYABLE {
        let start = attributes(people, 1, [0; 8]);
        let vitality = start[Attribute::Vitality.index()];
        total_life += max_life(vitality, 1, 0, 0);
        assert_eq!(starting_gold(people), 12);
        assert_eq!(
            first_quest_gold(people),
            u32::from(start[Attribute::Charisma.index()] / 2)
        );
        let mut previous = start;
        for lvl in 1..=MAX_LEVEL {
            let values = attributes(people, lvl, [0; 8]);
            for block in values.as_chunks::<4>().0 {
                assert_eq!(block.iter().sum::<u8>(), 16 + lvl - 1);
            }
            for (now, before) in values.into_iter().zip(previous) {
                assert!((before..=before + 1).contains(&now));
            }
            previous = values;
        }
        let after = attributes(people, 9, [0; 8]);
        for offset in [0, 4] {
            let mut deltas: [u8; 4] =
                std::array::from_fn(|i| after[offset + i] - start[offset + i]);
            deltas.sort_unstable();
            assert_eq!(
                deltas,
                if people == People::Human {
                    [2; 4]
                } else {
                    [1, 2, 2, 3]
                }
            );
        }
    }
    assert_eq!(usize::from(total_life), 5 * People::PLAYABLE.len());
}

#[test]
fn xp_thresholds_are_exact_and_capped() {
    assert_eq!(level(0), 1);
    assert_eq!(xp_for(1), 0);
    assert_eq!(xp_for(2), 100);
    assert_eq!(xp_for(3), 210);
    for lvl in 2..=MAX_LEVEL {
        assert_eq!(level(xp_for(lvl) - 1), lvl - 1);
        assert_eq!(level(xp_for(lvl)), lvl);
    }
    assert_eq!(MAX_XP, 16_660);
    assert_eq!(xp_for(u8::MAX), MAX_XP);
    assert_eq!(level(u32::MAX), MAX_LEVEL);
    assert_eq!(free_budget(MAX_LEVEL), 10);
    assert_eq!(victory_xp(u8::MAX), 0);
    assert_eq!([0, 1, 2].map(risk), [1, 2, 3]);
}

#[test]
fn allocations_are_bounded_and_reset_cannot_heal() {
    let mut hero = legacy_hero();
    assert!(hero.valid());
    assert_eq!(
        (hero.current_life(), hero.max_life(), hero.regen_tenths()),
        (5, 5, 14)
    );
    let point = Progress::Allocate(Attribute::Vitality);
    assert!(!point.apply(&mut hero));
    hero.rpg.xp = xp_for(5);
    assert!(point.apply(&mut hero));
    assert_eq!((hero.current_life(), hero.max_life()), (5, 6));
    let before = hero.clone();
    assert!(!point.apply(&mut hero));
    assert_eq!(hero, before);
    hero.set_life(4, 8);
    assert!(Progress::ResetAttributes.apply(&mut hero));
    assert_eq!(
        (hero.current_life(), hero.max_life(), hero.rpg.recovery),
        (4, 5, 8)
    );
    assert!(hero.valid());
}

#[test]
fn equipment_preview_and_clamping_share_a_single_cap() {
    let mut hero = legacy_hero();
    assert_eq!(hero.max_life_with_equipment(7), 6);
    let before = hero.current_life();
    hero.equipped.push(Item::Band);
    hero.set_life(before, 0);
    assert_eq!((hero.current_life(), hero.max_life()), (5, 6));
    hero.set_life(6, 8);
    assert_eq!(hero.rpg.recovery, 0);
    hero.equipped.clear();
    hero.set_life(6, 8);
    assert_eq!(hero.rpg.life, Some(5));
    assert!(hero.valid());
    assert_eq!(
        [1, 9, 10, 20, 30, 40, 50].map(gear_cap),
        [1, 1, 2, 3, 4, 5, 5]
    );
    assert_eq!(max_life(u8::MAX, u8::MAX, u8::MAX, u8::MAX), MAX_LIFE);
}

#[test]
fn malformed_allocations_are_rejected_and_preview_arithmetic_is_bounded() {
    let mut hero = legacy_hero();
    hero.rpg.allocated = [u8::MAX; 8];
    assert!(!hero.valid());
    let effects = hero.effects();
    assert_eq!(effects.speed_percent, MAX_SPEED_PERCENT);
    assert_eq!(effects.aggro_percent, MAX_AGGRO_PERCENT);
    assert_eq!(hero.adjusted_risk(1), 1);
    assert_eq!(hero.max_life(), MAX_LIFE);
}

#[test]
fn each_enchanted_piece_grants_its_affinity_only_while_worn() {
    let mut hero = legacy_hero();
    let base = hero.attributes();
    for item in Item::ALL {
        let Some((attribute, amount)) = item.attribute_bonus() else {
            assert!(
                !item.equippable() || item.rarity() == Rarity::Normal,
                "{item:?}"
            );
            continue;
        };
        assert!(item.equippable());
        assert_ne!(attribute, Attribute::Vitality);
        assert_eq!(amount, item.rarity() as u8);
        hero.inventory = vec![item];
        assert_eq!(hero.attributes(), base);
        let preview = hero.max_life_with_equipment(item.bonus());
        hero.equipped.push(item);
        let mut expected = base;
        expected[attribute.index()] += amount;
        assert_eq!(hero.attributes(), expected);
        assert_eq!(hero.max_life(), preview);
        assert!(hero.valid());
        hero.equipped.clear();
    }
}

#[test]
fn enchanted_gear_stacks_with_allocations_before_deriving_modifiers() {
    let mut hero = legacy_hero();
    hero.rpg.xp = xp_for(5);
    hero.inventory = vec![Item::Pauldrons, Item::EmberHeart, Item::OracleEye];
    hero.equipped = vec![Item::Pauldrons, Item::EmberHeart];
    assert!(Progress::Allocate(Attribute::Constitution).apply(&mut hero));
    // Five innate and earned, one invested, two from shoulders, three from neck.
    assert_eq!(hero.attributes()[Attribute::Constitution.index()], 11);
    assert_eq!(hero.regen_tenths(), 21);
    assert_eq!(hero.effects().heal_percent, 10);
    assert_eq!(hero.heal_bonus_cap(), 1);
    hero.equipped[1] = Item::OracleEye;
    assert_eq!(hero.regen_tenths(), 18);
    assert_eq!(hero.effects().heal_percent, 20);
    assert_eq!(hero.heal_bonus_cap(), 2);
    hero.equipped.clear();
    assert_eq!(hero.effects().heal_percent, 0);
    assert_eq!(hero.heal_bonus_cap(), 1);
}
