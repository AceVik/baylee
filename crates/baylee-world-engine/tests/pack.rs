//! A package loads completely or never becomes reachable.

use baylee_world_engine::{
    ContentError, MAX_PACK_BYTES, PackFormat, STARTER_PACK, Simulation, World,
};
use baylee_world_protocol::{Appearance, BossOpening, Character, Item, Point, Zone, rpg};
use serde_json::{Value, json};

const SOURCE: &[u8] = include_bytes!("../content/sonnenhain.json");

fn change(change: impl FnOnce(&mut Value)) -> Result<World, ContentError> {
    let mut file: Value = serde_json::from_slice(SOURCE).unwrap();
    change(&mut file);
    World::from_json(&serde_json::to_vec(&file).unwrap())
}

#[test]
fn only_the_embedded_world_shares_validated_data() {
    let first = World::builtin().unwrap();
    let second = World::builtin().unwrap();
    let area = first.zone(Zone::Town);
    assert!(std::ptr::eq(area, second.zone(Zone::Town)));
    let id = uuid::Uuid::now_v7();
    let mut one = Simulation::new(&first, Zone::Town);
    let mut two = Simulation::new(&second, Zone::Town);
    assert!(one.enter(id, area.spawn));
    assert!(!two.move_to(id, area.spawn));
    assert!(two.enter(id, area.spawn));
    assert!(two.move_to(id, area.spawn));

    // Replacing a file at the same path must invalidate its old contents.
    let path = std::env::temp_dir().join(format!("baylee-world-{id}.json"));
    std::fs::write(&path, SOURCE).unwrap();
    let custom = World::load(&path).unwrap();
    assert_ne!(custom.digest(), first.digest());
    std::fs::write(&path, b"{}").unwrap();
    let rejected = World::load(&path);
    std::fs::remove_file(path).unwrap();
    assert!(rejected.is_err());
    assert!(std::ptr::eq(
        area,
        World::builtin().unwrap().zone(Zone::Town)
    ));
}

#[test]
fn only_enemies_can_be_authored_as_aggressive() {
    assert!(change(|file| file["town"]["npcs"][0]["disposition"] = json!("Aggressive")).is_err());
    assert!(change(|file| file["forest"]["npcs"][0]["disposition"] = json!("Unknown")).is_err());
}

#[test]
fn authored_quests_cannot_overlap_personal_story_ids() {
    assert!(change(|pack| pack["quests"][0]["id"] = json!(64_999)).is_ok());
    for id in [65_000, 65_001, 65_003, u16::MAX] {
        assert!(matches!(
            change(|pack| pack["quests"][0]["id"] = json!(id)),
            Err(ContentError::Quest { id: rejected, .. }) if rejected == id
        ));
    }
}

#[test]
fn adding_an_inhabitant_requires_only_authored_data() {
    let builtin = World::builtin().unwrap();
    let same = World::load(std::path::Path::new("content/sonnenhain.json")).unwrap();
    assert_ne!(same.digest(), builtin.digest());
    assert_eq!(same.quests(), builtin.quests());
    assert_eq!(builtin.digest().len(), 64);
    let extra = change(|data| {
        let mut npc = data["town"]["npcs"][4].clone();
        npc["id"] = json!(50);
        npc["name"] = json!({"de": "Mole", "en": "Mole"});
        npc["at"] = json!({"x": -44,"z": 74});
        data["town"]["npcs"].as_array_mut().unwrap().push(npc);
        data["town"]["patrols"].as_array_mut().unwrap().push(json!({
            "id": 50, "route": [{ "x": -44, "z": 25 }, { "x": -24, "z": 25 }]
        }));
    })
    .unwrap();
    assert_ne!(extra.digest(), same.digest());
    let (zone, npc) = extra.npc(50).unwrap();
    assert_eq!(zone, Zone::Town);
    assert_eq!(npc.at, Point { x: -44, z: 74 });
    assert_eq!(npc.name.de, "Mole");
    assert!(extra.zone(zone).patrols(npc.id));
    assert!(builtin.npc(50).is_none());
}

#[test]
fn compiled_and_editor_packages_match_and_reject_bad_frames() {
    let bytes = STARTER_PACK.to_vec();
    assert!(bytes.starts_with(b"BAYWORLD\x01"));
    let json = PackFormat::Json.convert(&bytes).unwrap();
    assert_eq!(PackFormat::Binary.convert(&json).unwrap(), bytes);
    for len in [0, 7, 8, 9, bytes.len() - 1] {
        assert!(World::from_bytes(&bytes[..len]).is_err());
    }
    let mut invalid = bytes;
    invalid.push(0);
    assert!(matches!(
        World::from_bytes(&invalid),
        Err(ContentError::Binary)
    ));
    invalid[8] = 9;
    assert!(matches!(
        World::from_bytes(&invalid),
        Err(ContentError::Format(9))
    ));
    invalid.resize(MAX_PACK_BYTES + 1, 0);
    assert!(matches!(
        World::from_bytes(&invalid),
        Err(ContentError::TooLarge)
    ));
}

#[test]
fn tiers_are_private_local_enemy_data_and_absence_means_standard() {
    let world = World::builtin().unwrap();
    assert_eq!([world.tier(7), world.tier(8), world.tier(9)], [0, 1, 2]);
    assert_eq!(world.tier(19), 1);
    let no_tiers = change(|data| {
        data["forest"].as_object_mut().unwrap().remove("tiers");
    })
    .unwrap();
    assert_eq!(no_tiers.tier(9), 0);
    assert!(change(|data| data["forest"]["tiers"][0]["id"] = json!(4)).is_err());
    assert!(change(|data| data["forest"]["tiers"][0]["tier"] = json!(3)).is_err());
    assert!(change(|data| data["forest"]["tiers"][0]["id"] = json!(9)).is_err());
    assert!(change(|data| data["forest"]["tiers"][0]["id"] = json!(10)).is_err());
}

#[test]
fn rewards_are_unique_to_local_enemies_and_bound_the_respawn_time() {
    let world = World::builtin().unwrap();
    let boss = world.loot(24).unwrap();
    assert_eq!(boss.gear, Some(Item::Crown));
    assert_eq!(boss.level, Some(15));
    assert!(boss.card);
    assert_eq!(world.loot(20), None);
    let plain = change(|data| {
        data["forest"].as_object_mut().unwrap().remove("loot");
    })
    .unwrap();
    assert_eq!(plain.loot(7), Some(baylee_world_engine::Loot::standard(7)));
    for (field, invalid) in [
        ("id", 8),
        ("id", 10),
        ("id", 24),
        ("gold", 0),
        ("respawn_secs", 0),
        ("respawn_secs", 3601),
        ("level", 0),
        ("level", 51),
        ("xp", -1),
        ("xp", 65_536),
        ("risk", 0),
        ("risk", 100),
        ("enemy_life", 0),
        ("enemy_life", 31),
    ] {
        assert!(change(|data| data["forest"]["loot"][0][field] = json!(invalid)).is_err());
    }
}

#[test]
fn progression_overrides_survive_binary_export() {
    let mut source: Value = serde_json::from_slice(SOURCE).unwrap();
    source["forest"]["loot"][0]["level"] = json!(50);
    source["forest"]["loot"][0]["xp"] = json!(0);
    source["forest"]["loot"][0]["risk"] = json!(99);
    source["forest"]["loot"][0]["enemy_life"] = json!(30);
    source["forest"]["loot"][0]["enemy_opening"] = json!("Insight");
    let binary = PackFormat::Binary
        .convert(&serde_json::to_vec(&source).unwrap())
        .unwrap();
    let world = World::from_bytes(&binary).unwrap();
    let loot = world.loot(7).unwrap();
    assert_eq!(loot.level, Some(50));
    assert_eq!((loot.xp, loot.risk), (Some(0), Some(99)));
    assert_eq!(loot.enemy_life, Some(30));
    assert_eq!(loot.enemy_opening, Some(BossOpening::Insight));
    let legacy_world = change(|data| {
        data["forest"]["loot"][0]
            .as_object_mut()
            .unwrap()
            .remove("level");
    })
    .unwrap();
    let legacy = legacy_world.loot(7).unwrap();
    assert_eq!(legacy.level, None);
    assert_eq!((legacy.xp, legacy.risk), (None, None));
    assert_eq!((legacy.enemy_life, legacy.enemy_opening), (None, None));
    assert!(change(|data| data["forest"]["loot"][0]["enemy_opening"] = json!("Unknown")).is_err());
}

#[test]
fn repeatable_encounters_award_experience_at_every_level_before_the_cap() {
    let world = World::builtin().unwrap();
    let enemies: Vec<_> = world
        .regions()
        .iter()
        .flat_map(|&zone| &world.zone(zone).npcs)
        .filter_map(|npc| world.loot(npc.id))
        .map(|loot| {
            let tier = world.tier(loot.id);
            (
                loot.level.unwrap_or_else(|| rpg::enemy_level(tier)),
                loot.xp.map_or_else(|| rpg::victory_xp(tier), u32::from),
            )
        })
        .collect();
    let mut hero: Character = serde_json::from_value(json!({
        "id": uuid::Uuid::now_v7(), "revision": 1, "appearance": Appearance::default(),
        "starter": 0, "zone": "Town", "at": Point::default(), "gold": 12,
        "inventory": [], "equipped": [], "completed": [], "active": null,
        "won": false, "earned": false, "victories": 0
    }))
    .unwrap();
    for level in 1..rpg::MAX_LEVEL {
        hero.rpg.xp = rpg::xp_for(level);
        assert!(
            enemies.iter().any(|&(enemy, base)| {
                enemy <= level + 5 && hero.encounter_xp(base, enemy, false) > 0
            }),
            "no repeatable XP source near hero level {level}"
        );
    }
}

#[test]
fn each_handover_leads_to_the_next_speaker_and_the_paper_boat_returns_to_town() {
    let world = World::builtin().unwrap();
    let chain = world.quests();
    for pair in chain.windows(2) {
        assert_eq!(pair[0].to, pair[1].from, "after quest {}", pair[0].id);
    }

    // Returning players who finished the three sparks start at Mira. The
    // forest duel is required on the way out, before delivering Jori's news.
    let mut completed = vec![1, 2, 3, 4, 5, 6];
    for (id, from, to, destination, win) in [
        (7, 1, 11, Zone::Town, false),
        (8, 11, 12, Zone::Town, false),
        (9, 12, 16, Zone::Forest, false),
        (10, 16, 17, Zone::Forest, true),
        (11, 17, 15, Zone::Town, false),
    ] {
        let quest = chain.iter().find(|q| !completed.contains(&q.id)).unwrap();
        assert_eq!((quest.id, quest.from, quest.to), (id, from, to));
        assert_eq!(world.npc(quest.to).unwrap().0, destination);
        assert_eq!(quest.win, win);
        assert!(quest.gold > 0 && !quest.card);
        completed.push(id);
    }
}

#[test]
fn recorded_shop_promises_match_the_stock() {
    let world = World::builtin().unwrap();
    let price = |id, item| {
        let (_, merchant) = world.npc(id).unwrap();
        merchant
            .offers
            .iter()
            .find(|offer| offer.item == item)
            .unwrap()
            .price
    };
    // Jan promises a discount on the market boots. Kuno names his price.
    assert!(price(13, Item::Boots) < price(3, Item::Boots));
    assert_eq!(price(18, Item::Charm), 7);
    // Both visible cosmetic slots are affordable before the first quest.
    assert!(price(3, Item::Mantle) + price(4, Item::Hood) <= 12);
}

#[test]
fn patrols_leave_space_to_pick_individual_speakers() {
    let world = World::builtin().unwrap();
    for zone in Zone::ALL {
        let mut sim = Simulation::new(&world, zone);
        let mut people = world.zone(zone).npcs.clone();
        // Every shipped route makes at least one full circuit in 500 ticks.
        for tick in 1..=500 {
            for step in sim.tick().npcs {
                people.iter_mut().find(|n| n.id == step.id).unwrap().at = step.at;
            }
            for (i, a) in people.iter().enumerate() {
                for b in &people[i + 1..] {
                    assert!(
                        a.at.distance_squared(b.at) >= 20 * 20,
                        "{zone:?} tick {tick}: {} at {:?} and {} at {:?} are less than two metres apart",
                        a.name.en,
                        a.at,
                        b.name.en,
                        b.at
                    );
                }
            }
        }
    }
}

#[test]
fn reject_ambiguous_malformed_or_oversized_data() {
    assert!(matches!(
        World::from_json(&vec![0; 524_289]),
        Err(ContentError::TooLarge)
    ));
    assert!(matches!(
        change(|data| data["version"] = json!(5)),
        Err(ContentError::Version(5))
    ));
    assert!(matches!(
        change(|data| data["unknown"] = json!("field")),
        Err(ContentError::Json { .. })
    ));
    assert!(change(|data| data["forest"]["npcs"][1]["id"] = json!(1)).is_err());
    assert!(
        change(|data| data["town"]["npcs"][0]["appearance"]["style"] =
            json!(baylee_world_protocol::Appearance::STYLES))
        .is_err()
    );
    assert!(change(|data| data["town"]["npcs"][0]["voice"] = json!("../bad")).is_err());
    assert!(change(|data| data["forest"]["npcs"][0]["dialogue"]["en"] = json!("")).is_err());
    assert!(change(|data| data["town"]["npcs"][2]["offers"][1]["item"] = json!("Band")).is_err());
    assert!(change(|data| data["town"]["npcs"][2]["offers"][0]["price"] = json!(0)).is_err());
}

#[test]
fn two_region_packs_retain_explicit_travel_and_original_arrivals() {
    let mut legacy: Value = serde_json::from_slice(SOURCE).unwrap();
    {
        let data = &mut legacy;
        data["version"] = json!(1);
        data.as_object_mut().unwrap().remove("dungeon");
        data["quests"].as_array_mut().unwrap().truncate(11);
        for zone in ["town", "forest"] {
            let area = data[zone].as_object_mut().unwrap();
            for key in ["exits", "profiles", "loot", "scenery"] {
                area.remove(key);
            }
        }
    }
    let json = serde_json::to_vec(&legacy).unwrap();
    let binary = PackFormat::Binary.convert(&json).unwrap();
    let world = World::from_bytes(&binary).unwrap();
    let restored = PackFormat::Json.convert(&binary).unwrap();
    assert_eq!(World::from_json(&restored).unwrap().regions().len(), 2);
    assert_eq!(world.regions(), [Zone::Town, Zone::Forest]);
    let forest = world.zone(Zone::Forest);
    assert_eq!(forest.gate(forest.exit), Some(Zone::Town));
    assert!(forest.crossing(Point::default(), forest.exit).is_none());
    assert_eq!(
        world.landing(Zone::Forest, Zone::Town),
        Some(world.zone(Zone::Town).spawn)
    );
    assert!(world.landing(Zone::Forest, Zone::Dungeon).is_none());
    assert!(world.npc(24).is_none());
}

#[test]
fn reject_missing_ambiguous_or_impassable_gates_and_unwinnable_objectives() {
    assert!(change(|data| data["dungeon"] = Value::Null).is_err());
    assert!(change(|data| data["town"]["exit"]["z"] = json!(-211)).is_err());
    assert!(change(|data| data["town"]["exits"] = json!([])).is_err());
    assert!(change(|data| data["town"]["exits"][0]["to"] = json!("Town")).is_err());
    assert!(change(|data| data["forest"]["exits"][1]["to"] = json!("Town")).is_err());
    assert!(change(|data| data["forest"]["exits"][1]["edge"]["z"] = json!(-215)).is_err());
    assert!(
        change(|data| data["forest"]["exits"][1]["at"] = json!({"x": -51, "z": -182})).is_err()
    );
    assert!(change(|data| data["dungeon"]["exits"][0]["to"] = json!("Town")).is_err());
    assert!(change(|data| data["dungeon"]["exits"][0]["edge"]["x"] = json!(48)).is_err());
    assert!(change(|data| data["quests"][0]["enemy"] = json!(21)).is_err());
    assert!(change(|data| data["quests"][14]["enemy"] = json!(20)).is_err());
    assert!(change(|data| data["quests"][14]["enemy"] = json!(999)).is_err());
}

#[test]
fn reject_broken_quest_links_and_closed_roads() {
    assert!(change(|data| data["quests"][0]["from"] = json!(999)).is_err());
    assert!(change(|data| data["quests"][0]["to"] = json!(8)).is_err());
    assert!(change(|data| data["quests"][2]["id"] = json!(1)).is_err());
    assert!(change(|data| data["forest"]["patrols"][1]["id"] = json!(1)).is_err());
    assert!(change(|data| data["town"]["patrols"][0]["route"][0] = json!({"x":0,"z":0})).is_err());
    assert!(change(|data| data["town"]["obstacles"][0]["Rect"]["max"]["z"] = json!(-111)).is_err());
    assert!(change(|data| data["town"]["obstacles"][8]["Rect"]["max"]["x"] = json!(26)).is_err());
    assert!(change(|data| data["town"]["obstacles"][10]["Disc"]["radius"] = json!(-1)).is_err());
}
