use super::*;
use crate::progression::{create, reward};
use baylee_world_protocol::{Appearance, Item, Outcome, Zone};

fn arrival(world: &World) -> Character {
    let mut hero = create(Appearance::default(), 0, Point::default()).unwrap();
    hero.decks = Default::default();
    hero.zone = Zone::Forest;
    hero.at = world.npc(7).unwrap().1.at;
    hero
}

#[test]
fn a_full_bag_leaves_the_drop_available_for_later() {
    let world = World::builtin().unwrap();
    let mut hero = arrival(&world);
    for _ in 0..baylee_world_protocol::BAG_SIZE {
        assert!(hero.grant(Item::Boots));
    }
    let id = Uuid::now_v7();
    hero.drops.push(GroundDrop {
        id,
        zone: hero.zone,
        at: hero.at,
        prize: Prize::Gear(Item::Band),
    });
    let saved = hero.clone();
    assert!(hero.valid());
    assert_eq!(pickup(&world, &mut hero, id), Err(Notice::BagFull));
    assert_eq!(hero, saved);
    assert!(hero.withdraw(0, Item::Boots, 1));
    pickup(&world, &mut hero, id).unwrap();
    assert!(hero.drops.is_empty());
    assert!(hero.inventory.contains(&Item::Band));
    assert!(hero.valid());
}

#[test]
fn a_new_wall_at_a_saved_drop_moves_it_to_the_owner() {
    let world = World::builtin().unwrap();
    let mut hero = arrival(&world);
    hero.drops.push(GroundDrop {
        id: Uuid::now_v7(),
        zone: Zone::Town,
        at: Point::default(),
        prize: Prize::Gear(Item::Band),
    });
    assert!(restore(&world, &mut hero));
    assert_eq!(hero.drops[0].zone, hero.zone);
    assert_eq!(hero.drops[0].at, hero.at);
    assert!(!restore(&world, &mut hero));
}

#[test]
fn each_seat_rolls_from_its_opponent_and_recovery_repeats_the_same_result() {
    let world = World::builtin().unwrap();
    let encounter = Uuid::now_v7();
    for starter in 0..3 {
        for tier in 0..3 {
            let mut hero = arrival(&world);
            hero.starter = starter;
            let frozen = Loot {
                site: Some(Point { x: 25, z: 111 }),
                tier: Some(tier),
                ..world.loot(7).unwrap()
            };
            let mut retry = hero.clone();
            for c in [&mut hero, &mut retry] {
                reward(&world, c, Outcome::Victory, Some(frozen), encounter);
            }
            assert_eq!(hero, retry);
            assert!(hero.valid());
            assert!(hero.inventory.is_empty() && hero.cards.is_empty());
            assert_eq!(hero.gold, 12 + u32::from(frozen.gold));
            let deck = decks::starter(decks::enemy_starter(tier, starter).unwrap(), false).unwrap();
            let index = hero
                .drops
                .iter()
                .find_map(|d| match d.prize {
                    Prize::Card(index) => Some(usize::from(index)),
                    Prize::Gear(_) => None,
                })
                .unwrap();
            assert!(deck[index] > 0);
            assert!(!matches!(
                decks::CARDS[index],
                "Forest" | "Plains" | "Island"
            ));
            assert!(decks::owned(&hero)[index] < 4);
            for drop in &hero.drops {
                assert!(
                    world
                        .zone(drop.zone)
                        .traversable(frozen.site.unwrap(), drop.at)
                );
                assert!(near(frozen.site.unwrap(), drop.at));
            }
        }
    }
}

#[test]
fn pending_cards_reserve_room_and_a_capped_pickup_is_retriable() {
    let world = World::builtin().unwrap();
    let mut hero = arrival(&world);
    hero.cards = vec![99; decks::CARDS.len()];
    let index = decks::CARDS
        .iter()
        .position(|&s| s == "Giant Growth")
        .unwrap();
    hero.cards[index] -= 1;
    let key = u16::try_from(index).unwrap();
    let list = opponent_cards(hero.starter, 0, None).unwrap();
    assert_eq!(card(&hero, &list, 0), Some(Prize::Card(key)));
    let id = Uuid::now_v7();
    hero.drops.push(GroundDrop {
        id,
        zone: hero.zone,
        at: hero.at,
        prize: Prize::Card(key),
    });
    assert_eq!(card(&hero, &list, 0), None);
    // A trade fills the last spot after this card was rolled.
    assert!(hero.grant_card(key));
    let before = hero.clone();
    assert_eq!(pickup(&world, &mut hero, id), Err(Notice::Owned));
    assert_eq!(before, hero);
    assert!(hero.sell_card(key));
    pickup(&world, &mut hero, id).unwrap();
    assert!(hero.drops.is_empty());
    assert_eq!(hero.cards[index], 99);
    assert!(hero.valid());
}

#[test]
fn expedition_card_rewards_use_the_matched_library_and_tradable_prefix() {
    let world = World::builtin().unwrap();
    let loot = world.loot(7).unwrap();
    let tier = world.tier(loot.id);
    let encounter = Uuid::now_v7();
    for starter in 0..3 {
        let foe = decks::enemy_starter(tier, starter).unwrap();
        let commander = usize::from(expedition::commander(foe).unwrap());
        let basic = usize::from(expedition::basic(foe).unwrap());
        for size in expedition::SIZES {
            let mut hero = arrival(&world);
            hero.starter = starter;
            hero.rpg.xp = baylee_world_protocol::rpg::xp_for(expedition::min_level(size).unwrap());
            hero.decks[usize::from(starter)] = expedition::starter(starter, size).unwrap().to_vec();
            let list = expedition::starter(foe, size).unwrap();
            let expected = opponent_cards(starter, tier, Some(size)).unwrap();
            assert_eq!(expected[commander], 0);
            for (index, &count) in expected.iter().enumerate() {
                if index != commander {
                    assert_eq!(count, list[index]);
                }
            }
            scatter(&world, &mut hero, loot, encounter);
            let mut found = false;
            for drop in &hero.drops {
                if let Prize::Card(index) = drop.prize {
                    let index = usize::from(index);
                    assert!(index < decks::CARDS.len() && index != commander && index != basic);
                    assert!(list[index] > 0);
                    found = true;
                }
            }
            assert!(found, "starter {starter}, Expedition size {size}");
        }
    }
}

#[test]
fn luck_can_upgrade_bonus_gear_without_creating_a_drop() {
    let world = World::builtin().unwrap();
    let loot = Loot {
        tier: Some(0),
        ..world.loot(7).unwrap()
    };
    let ordinary = loot.roll(0).unwrap();
    let mythic = loot.roll(749).unwrap();
    assert!(mythic.rarity() > ordinary.rarity());
    assert_eq!(bonus_gear(loot, 0, true, 749), Some(Prize::Gear(mythic)));
    assert_eq!(bonus_gear(loot, 0, false, 749), Some(Prize::Gear(ordinary)));
    assert_eq!(bonus_gear(loot, 749, true, 0), Some(Prize::Gear(mythic)));
    assert_eq!(bonus_gear(loot, 750, true, 749), None);
}

#[test]
fn an_extra_card_roll_respects_the_space_reserved_by_the_ordinary_drop() {
    let world = World::builtin().unwrap();
    let mut hero = arrival(&world);
    hero.id = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0001);
    let chance = u32::from(hero.effects().card_percent);
    assert!(chance > 0);
    let encounter = (0..256_u16)
        .map(|salt| Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0001_0000 | u128::from(salt)))
        .find(|&id| roll(id, hero.id, 4).1 % 100 < chance)
        .unwrap();
    let loot = world.loot(7).unwrap();
    let mut capped = hero.clone();
    scatter(&world, &mut hero, loot, encounter);
    assert_eq!(
        hero.drops
            .iter()
            .filter(|drop| matches!(drop.prize, Prize::Card(_)))
            .count(),
        2
    );
    capped.cards = vec![99; decks::CARDS.len()];
    let index = decks::CARDS
        .iter()
        .position(|&s| s == "Giant Growth")
        .unwrap();
    capped.cards[index] -= 1;
    scatter(&world, &mut capped, loot, encounter);
    let card_drops: Vec<_> = capped
        .drops
        .iter()
        .filter(|drop| matches!(drop.prize, Prize::Card(_)))
        .map(|drop| drop.prize)
        .collect();
    assert_eq!(card_drops, [Prize::Card(u16::try_from(index).unwrap())]);
}

#[test]
fn pickup_requires_ownership_reach_and_a_clear_path_and_cannot_replay() {
    let world = World::builtin().unwrap();
    let mut hero = arrival(&world);
    let mut guest = arrival(&world);
    let encounter = Uuid::now_v7();
    for c in [&mut hero, &mut guest] {
        reward(&world, c, Outcome::Victory, world.loot(7), encounter);
    }
    let band = hero
        .drops
        .iter()
        .find(|d| d.prize == Prize::Gear(Item::Band))
        .copied()
        .unwrap();
    assert_eq!(
        pickup(&world, &mut guest, band.id),
        Err(Notice::Unavailable)
    );
    for (zone, at) in [(Zone::Town, band.at), (Zone::Forest, Point::default())] {
        let mut away = hero.clone();
        away.zone = zone;
        away.at = at;
        let before = away.clone();
        assert_eq!(pickup(&world, &mut away, band.id), Err(Notice::TooFar));
        assert_eq!(away, before);
    }
    let mut blocked = hero.clone();
    blocked.at = Point { x: 37, z: -106 };
    blocked.drops[0].at = Point { x: 65, z: -106 };
    assert!(near(blocked.at, blocked.drops[0].at));
    assert_eq!(pickup(&world, &mut blocked, band.id), Err(Notice::TooFar));
    pickup(&world, &mut hero, band.id).unwrap();
    assert_eq!(hero.inventory, [Item::Band]);
    let saved = hero.clone();
    assert_eq!(pickup(&world, &mut hero, band.id), Err(Notice::Unavailable));
    assert_eq!(hero, saved);
    let card = hero
        .drops
        .iter()
        .find(|d| matches!(d.prize, Prize::Card(_)))
        .copied()
        .unwrap();
    let Prize::Card(index) = card.prize else {
        unreachable!()
    };
    let before = decks::owned(&hero);
    pickup(&world, &mut hero, card.id).unwrap();
    let index = usize::from(index);
    assert_eq!(decks::owned(&hero)[index], before[index] + 1);
    assert!(hero.valid());
}

#[test]
fn equipped_gold_bonus_is_automatic_and_a_full_ground_never_loses_existing_loot() {
    let world = World::builtin().unwrap();
    let mut hero = arrival(&world);
    assert!(hero.grant(Item::SunSeal));
    crate::progression::equip(&mut hero, Item::SunSeal, true).unwrap();
    hero.drops = (0..DROP_LIMIT)
        .map(|_| GroundDrop {
            id: Uuid::now_v7(),
            zone: hero.zone,
            at: hero.at,
            prize: Prize::Gear(Item::Beeswax),
        })
        .collect();
    let old = hero.clone();
    let loot = world.loot(7).unwrap();
    reward(
        &world,
        &mut hero,
        Outcome::Victory,
        Some(loot),
        Uuid::now_v7(),
    );
    assert_eq!(hero.drops, old.drops);
    assert_eq!(
        hero.gold,
        old.gold + u32::from(loot.gold + Item::SunSeal.gold_bonus() + Item::Band.value())
    );
    assert!(hero.valid());
}
