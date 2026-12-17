//! The sold and dropped items together cover the Adventure catalogue.
use baylee_world_engine::{Loot, World};
use baylee_world_protocol::{Item, Point, Rarity, decks};
use std::collections::BTreeSet;

#[test]
fn legacy_reservations_cannot_generate_an_additional_reward() {
    let old = r#"{"id":7,"gold":6,"gear":"Band","card":false,"respawn_secs":25}"#;
    let mut loot: Loot = serde_json::from_str(old).unwrap();
    assert!(loot.valid());
    assert_eq!(serde_json::to_string(&loot).unwrap(), old);
    assert_eq!(loot.roll(0), None);
    loot.tier = Some(3);
    assert!(!loot.valid());
    assert_eq!(loot.roll(0), None);
    loot.tier = Some(2);
    loot.site = Some(Point { x: 481, z: 0 });
    assert!(!loot.valid());
    loot.site = Some(Point::default());
    for item in [Item::Amber, Item::FaerieConclave] {
        loot.gear = Some(item);
        assert!(!loot.valid());
    }
}

#[test]
fn extra_drop_odds_improve_with_difficulty_and_exclude_shop_cards() {
    for (tier, expected) in [
        (0, [400, 240, 90, 18, 2]),
        (1, [240, 330, 230, 75, 15]),
        (2, [100, 290, 350, 215, 45]),
    ] {
        let loot = Loot {
            gear: Some(Item::Crown),
            tier: Some(tier),
            ..Loot::standard(24)
        };
        let mut counts = [0; 5];
        for item in (0..1000).filter_map(|roll| loot.roll(roll)) {
            assert_ne!(Some(item), loot.gear);
            assert!(item.card().is_none());
            assert!(item.rarity() != Rarity::Normal || item.stackable());
            counts[item.rarity() as usize] += 1;
        }
        assert_eq!(counts, expected);
    }
}

#[test]
fn all_stock_is_obtainable_and_only_selected_cards_are_sold() {
    let world = World::builtin().unwrap();
    let mut reachable = BTreeSet::new();
    let mut sold_cards = BTreeSet::new();
    for &zone in world.regions() {
        for npc in &world.zone(zone).npcs {
            for offer in &npc.offers {
                let resale = offer.item.card().map_or_else(
                    || offer.item.value(),
                    |key| decks::sale_price(u16::from(key)),
                );
                assert!(offer.price > resale);
                reachable.insert(offer.item);
                if let Some(key) = offer.item.card() {
                    sold_cards.insert(decks::CARDS[usize::from(key)]);
                }
            }
            if let Some(mut loot) = world.loot(npc.id) {
                loot.tier = Some(world.tier(npc.id));
                reachable.extend(loot.gear);
                // Sweep every rarity bucket across ten catalogue positions.
                reachable.extend((0..10_000).filter_map(|roll| loot.roll(roll)));
            }
        }
    }
    assert_eq!(
        sold_cards,
        BTreeSet::from([
            "Treetop Village",
            "Heroic Intervention",
            "Hexdrinker",
            "Faerie Conclave"
        ])
    );
    assert_eq!(reachable, Item::ALL.into_iter().collect());
}
