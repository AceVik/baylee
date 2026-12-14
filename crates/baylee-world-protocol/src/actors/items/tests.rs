use super::*;
use crate::{MAX_BONUS, decks};

#[test]
fn legacy_identifiers_and_visibility_are_stable() {
    let legacy = r#"["Band","Charm","Boots","Mantle","Pauldrons","Crown","Hood"]"#;
    let items = serde_json::from_str::<Vec<Item>>(legacy).unwrap();
    assert_eq!(items, &Item::ALL[..7]);
    assert_eq!(serde_json::to_string(&items).unwrap(), legacy);
    for (index, item) in Item::ALL.into_iter().enumerate() {
        assert_eq!(item as usize, index);
        assert_eq!(serde_json::to_value(item).unwrap(), item.key());
        assert_eq!(valid_equipment(&[item]), item.equippable());
        if let Some(model) = item.model() {
            assert!(items.contains(&model));
            assert_eq!(model.slot(), item.slot());
            assert_eq!(item.stack_limit(), 1);
            assert!(!valid_equipment(&[model, item]));
        } else {
            assert_eq!(item.slot(), Slot::Cargo);
            assert_eq!((item.bonus(), item.gold_bonus()), (0, 0));
            assert_eq!(item.stack_limit(), if item.stackable() { 99 } else { 0 });
        }
    }
}

#[test]
fn every_slot_has_each_rarity_and_a_full_set_respects_the_life_cap() {
    let mut best = Vec::new();
    for slot in [Head, Shoulders, Neck, Ring, Feet] {
        let pieces = Item::ALL.into_iter().filter(|item| item.slot() == slot);
        for rarity in Rarity::ALL {
            assert!(pieces.clone().any(|item| item.rarity() == rarity));
            let [red, green, blue] = rarity.rgb();
            assert_eq!(format!("#{red:02X}{green:02X}{blue:02X}"), rarity.hex());
        }
        best.push(pieces.max_by_key(|item| item.bonus()).unwrap());
    }
    assert!(valid_equipment(&best));
    assert_eq!(best.into_iter().map(Item::bonus).sum::<u8>(), MAX_BONUS);
}

#[test]
fn card_templates_resolve_to_deck_keys_with_room_for_a_purchase() {
    let pool = decks::collection(true, u32::MAX);
    let mut seen = Vec::new();
    for item in Item::ALL {
        if let Some(key) = item.card() {
            let index = usize::from(key);
            assert_eq!(decks::CARDS[index].replace(' ', ""), item.key());
            assert!(pool[index] < 4);
            assert!(!seen.contains(&key));
            seen.push(key);
            assert_eq!(item.stack_limit(), 0);
        } else {
            assert!(item.value() > 0);
        }
    }
    assert_eq!(seen.len(), 4);
}
