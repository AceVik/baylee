use super::*;
use crate::progression::{create, reward};
use baylee_world_protocol::{Appearance, Item, Outcome, Zone};

fn arrival(world: &World) -> Character {
    let mut hero = create(Appearance::default(), 0, Point::default()).unwrap();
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
    assert_eq!(card(&hero, 0, 0), Some(Prize::Card(key)));
    let id = Uuid::now_v7();
    hero.drops.push(GroundDrop {
        id,
        zone: hero.zone,
        at: hero.at,
        prize: Prize::Card(key),
    });
    assert_eq!(card(&hero, 0, 0), None);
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
