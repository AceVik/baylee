//! Integration contracts for the eastern regions and older packages.
use baylee_world_engine::{ContentError, PackFormat, STARTER_PACK, Simulation, World};
use baylee_world_protocol::{Disposition, NpcRole, Point, RegionMap, Zone, rpg};
use serde_json::{Value, json};
use uuid::Uuid;

const V2: &[u8] = include_bytes!("../content/sonnenhain.json");
const EAST: [Zone; 9] = [
    Zone::Meadow,
    Zone::Fen,
    Zone::Ridge,
    Zone::Capital,
    Zone::Harbor,
    Zone::Frost,
    Zone::Gorge,
    Zone::Bloom,
    Zone::Summit,
];

fn starter() -> Value {
    serde_json::from_slice(&PackFormat::Json.convert(STARTER_PACK).unwrap()).unwrap()
}

fn load(file: &Value) -> Result<World, ContentError> {
    World::from_json(&serde_json::to_vec(file).unwrap())
}

#[test]
fn region_graph_and_difficulty_come_from_the_loaded_pack() {
    let atlas = World::builtin().unwrap().atlas();
    let preview = RegionMap::starter();
    for zone in Zone::ALL {
        assert!(atlas.contains(zone));
        for dest in Zone::ALL {
            assert_eq!(atlas.links(zone, dest), preview.links(zone, dest));
        }
    }
    assert_eq!(atlas.levels(Zone::Meadow), Some((1, 3)));
    assert_eq!(atlas.levels(Zone::Fen), Some((4, 6)));
    assert_eq!(atlas.levels(Zone::Ridge), Some((7, 10)));
    assert_eq!(atlas.levels(Zone::Frost), Some((11, 15)));
    assert_eq!(atlas.levels(Zone::Gorge), Some((16, 20)));
    assert_eq!(atlas.levels(Zone::Bloom), Some((21, 25)));
    assert_eq!(atlas.levels(Zone::Summit), Some((26, 30)));
    assert_eq!(atlas.levels(Zone::Capital), None);
    assert_eq!(atlas.levels(Zone::Harbor), None);
    let old = World::from_json(V2).unwrap().atlas();
    assert!(old.links(Zone::Forest, Zone::Dungeon));
    assert!(!old.contains(Zone::Meadow));
    assert_eq!(old.levels(Zone::Meadow), None);
    assert_eq!(old.levels(Zone::Forest), Some((1, 10)));
}

#[test]
fn each_region_has_one_walkable_landing_independent_of_its_roads() {
    for world in [World::from_bytes(V2).unwrap(), World::builtin().unwrap()] {
        let map = world.atlas();
        for zone in Zone::ALL {
            if !world.regions().contains(&zone) {
                assert_eq!(map.waypoint(zone), None);
                continue;
            }
            let at = world.waypoint(zone);
            assert_eq!(map.waypoint(zone), Some(at));
            let area = world.zone(zone);
            assert!(area.traversable(area.spawn, at), "{zone:?}");
            assert!(at.distance_squared(area.spawn) <= 19 * 19);
            assert_eq!(area.crossing(area.spawn, at), None, "{zone:?}");
            assert!(
                area.exits
                    .iter()
                    .all(|gate| gate.at != at && gate.edge != at)
            );
        }
    }
}

#[test]
fn v2_keeps_its_three_leases_and_all_existing_people_and_quests() {
    let legacy = PackFormat::Binary.convert(V2).unwrap();
    let previous = World::from_bytes(&legacy).unwrap();
    assert_eq!(
        previous.regions(),
        [Zone::Town, Zone::Forest, Zone::Dungeon]
    );
    let world = World::builtin().unwrap();
    assert_eq!(world.quests(), previous.quests());
    for &zone in previous.regions() {
        let old = previous.zone(zone);
        let current = world.zone(zone);
        assert!(current.npcs.starts_with(&old.npcs));
        assert!(
            current.npcs[old.npcs.len()..]
                .iter()
                .all(|n| n.voice.is_none())
        );
        assert_eq!(current.spawn, old.spawn);
        for gate in &old.exits {
            assert_eq!(world.landing(gate.to, zone), Some(gate.at));
        }
        for npc in &old.npcs {
            assert_eq!(world.npc(npc.id), Some((zone, npc)));
            assert_eq!(world.loot(npc.id), previous.loot(npc.id));
            assert_eq!(world.tier(npc.id), previous.tier(npc.id));
        }
    }
    for zone in EAST {
        assert!(previous.zone(zone).exits.is_empty());
        assert!(!Simulation::new(&previous, zone).enter(Uuid::now_v7(), Point::default()));
        for npc in &world.zone(zone).npcs {
            assert_eq!(world.npc(npc.id), Some((zone, npc)));
            assert!(npc.voice.is_none());
            assert!(previous.npc(npc.id).is_none());
        }
    }
}

#[test]
fn missing_extra_or_duplicate_region_contents_fail_before_assignment() {
    let source = starter();
    assert_eq!(source["version"], 4);
    for name in [
        "dungeon", "meadow", "fen", "ridge", "capital", "harbor", "frost", "gorge", "bloom",
        "summit",
    ] {
        let mut incomplete = source.clone();
        incomplete.as_object_mut().unwrap().remove(name);
        assert!(matches!(
            load(&incomplete),
            Err(ContentError::Invalid { .. })
        ));
    }
    let mut extra: Value = serde_json::from_slice(V2).unwrap();
    extra["harbor"] = source["harbor"].clone();
    assert!(matches!(
        load(&extra),
        Err(ContentError::Invalid {
            zone: Zone::Harbor,
            ..
        })
    ));
    let mut conflict = source;
    conflict["harbor"]["npcs"][0]["id"] = conflict["meadow"]["npcs"][0]["id"].clone();
    assert!(matches!(
        load(&conflict),
        Err(ContentError::Invalid {
            zone: Zone::Harbor,
            ..
        })
    ));
}

#[test]
fn reciprocal_gates_do_not_make_a_disconnected_island_reachable() {
    let mut file = starter();
    // Keep each group's internal roads, including a return gate for each exit.
    for (name, neighbor) in [
        ("town", "Meadow"),
        ("meadow", "Town"),
        ("forest", "Fen"),
        ("fen", "Forest"),
    ] {
        let region = &mut file[name];
        region["exits"]
            .as_array_mut()
            .unwrap()
            .retain(|e| e["to"] != neighbor);
        region["exit"] = region["exits"][0]["at"].clone();
    }
    assert!(matches!(
        load(&file),
        Err(ContentError::Invalid {
            reason: "region unreachable from starting town",
            ..
        })
    ));
}

#[test]
fn private_combat_rows_cannot_reference_the_next_region() {
    let file = starter();
    let foreign = &file["fen"]["loot"][0]["id"];
    assert!(foreign.is_u64());
    let mut loot = file.clone();
    loot["ridge"]["loot"][0]["reinforcements"] = json!([foreign, 0, 0]);
    assert!(matches!(
        load(&loot),
        Err(ContentError::Invalid {
            zone: Zone::Ridge,
            ..
        })
    ));
    let mut tiers = file.clone();
    tiers["ridge"]["tiers"] = json!([{"id": foreign, "tier": 2}]);
    assert!(matches!(
        load(&tiers),
        Err(ContentError::Invalid {
            zone: Zone::Ridge,
            ..
        })
    ));
}

#[test]
fn the_eastern_frontier_offers_level_matched_encounters_without_a_quest() {
    let world = World::builtin().unwrap();
    for (zone, levels) in [
        (Zone::Meadow, 1..=3),
        (Zone::Fen, 4..=6),
        (Zone::Ridge, 7..=10),
        (Zone::Frost, 11..=15),
        (Zone::Gorge, 16..=20),
        (Zone::Bloom, 21..=25),
        (Zone::Summit, 26..=30),
    ] {
        let mut available = std::collections::BTreeSet::new();
        for npc in &world.zone(zone).npcs {
            if npc.role == NpcRole::Enemy {
                let loot = world.loot(npc.id).unwrap();
                let tier = world.tier(npc.id);
                let level = loot.level.unwrap_or_else(|| rpg::enemy_level(tier));
                assert!(levels.contains(&level), "{zone:?} enemy {}", npc.id);
                assert!(loot.xp.map_or_else(|| rpg::victory_xp(tier), u32::from) > 0);
                available.insert(level);
            }
        }
        assert_eq!(available, levels.collect());
    }
}

#[test]
fn both_districts_have_services_and_the_mill_road_avoids_ambushes() {
    let world = World::builtin().unwrap();
    for zone in [Zone::Capital, Zone::Harbor] {
        let area = world.zone(zone);
        assert!(area.npcs.iter().all(|n| n.role != NpcRole::Enemy));
        assert!(area.npcs.iter().any(|n| n.role == NpcRole::Merchant));
    }
    let west = world.landing(Zone::Town, Zone::Meadow).unwrap();
    let east = world.landing(Zone::Capital, Zone::Meadow).unwrap();
    let area = world.zone(Zone::Meadow);
    assert_eq!(west.z, east.z);
    assert!(area.traversable(west, east));
    patrols_clear_roads(&world, Zone::Meadow, |at| at.z.abs_diff(west.z) > 40);
}

#[test]
fn ridge_patrols_keep_the_two_trunk_roads_clear() {
    let world = World::builtin().unwrap();
    patrols_clear_roads(&world, Zone::Ridge, |at| {
        at.x.unsigned_abs() > 40 && at.z.unsigned_abs() > 40
    });
}

fn patrols_clear_roads(world: &World, zone: Zone, safe: impl Fn(Point) -> bool) {
    // A brand new hero has no aggro reduction. The safe lane stays out of
    // the four-metre sight radius through every patrol's first circuit.
    let mut sim = Simulation::new(world, zone);
    let mut enemies = world
        .zone(zone)
        .npcs
        .iter()
        .filter(|n| n.disposition == Disposition::Aggressive)
        .map(|n| (n.id, n.at))
        .collect::<std::collections::BTreeMap<_, _>>();
    for _ in 0..500 {
        for (&id, at) in &enemies {
            assert!(safe(*at), "ambush by {id} at {at:?} in {zone:?}");
        }
        for step in sim.tick().npcs {
            if let Some(at) = enemies.get_mut(&step.id) {
                *at = step.at;
            }
        }
    }
}
