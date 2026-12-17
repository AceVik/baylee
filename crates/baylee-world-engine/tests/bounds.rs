//! Neither a widened point on the wire nor a custom pack can bypass a
//! region's own boundary. Old packs retain their original crossing points.
use baylee_world_engine::{PackFormat, STARTER_PACK, Simulation, World};
use baylee_world_protocol::{Point, Zone};
use serde_json::{Value, json};
use uuid::Uuid;

fn legacy() -> Value {
    serde_json::from_slice(include_bytes!("../content/sonnenhain.json")).unwrap()
}

fn v3() -> Value {
    let mut file = legacy();
    file["version"] = json!(3);
    for (name, data) in [
        ("meadow", include_str!("../content/meadow.json")),
        ("fen", include_str!("../content/fen.json")),
        ("ridge", include_str!("../content/ridge.json")),
        ("capital", include_str!("../content/capital.json")),
        ("harbor", include_str!("../content/harbor.json")),
    ] {
        file[name] = serde_json::from_str(data).unwrap();
    }
    for (name, to, z) in [("town", "Meadow", 10), ("forest", "Fen", 65)] {
        file[name]["exits"].as_array_mut().unwrap().push(json!({
            "at": {"x":210, "z":z}, "to":to, "edge":{"x":235, "z":z}
        }));
    }
    file
}

#[test]
fn v3_keeps_the_inner_world_and_its_original_travel_points() {
    let bytes = PackFormat::Binary
        .convert(&serde_json::to_vec(&v3()).unwrap())
        .unwrap();
    let previous = World::from_bytes(&bytes).unwrap();
    let old = previous.atlas();
    let world = World::builtin().unwrap();
    assert_eq!(previous.regions(), &Zone::ALL[..8]);
    assert_eq!(previous.quests(), world.quests());
    assert!(!old.contains(Zone::Frost));
    for &zone in previous.regions() {
        let before = previous.zone(zone);
        let after = world.zone(zone);
        assert_eq!(before.radius(), 240);
        assert_eq!(old.radius(zone), 240);
        assert_eq!(before.spawn, after.spawn);
        assert!(after.npcs.starts_with(&before.npcs));
        for gate in &before.exits {
            let current = after.exits.iter().find(|e| e.to == gate.to).unwrap();
            assert_eq!(current.at, gate.at);
            assert_eq!(before.crossing(gate.at, gate.edge), Some(gate.to));
            if zone.is_wilderness() {
                assert_eq!(after.crossing(gate.at, gate.edge), None);
                assert!(!before.walkable(current.edge));
            } else {
                assert_eq!(gate.edge, current.edge);
            }
        }
    }
    let at = Point { x: 0, z: 241 };
    let mut sim = Simulation::new(&previous, Zone::Forest);
    let id = Uuid::now_v7();
    assert!(!sim.enter(id, at));
    assert!(sim.enter(id, previous.zone(Zone::Forest).spawn));
    assert!(!sim.move_to(id, at));
    let restored = PackFormat::Json.convert(&bytes).unwrap();
    assert_eq!(PackFormat::Binary.convert(&restored).unwrap(), bytes);
}

#[test]
fn fixed_width_regions_reject_outer_coordinates_in_every_authorable_layer() {
    let mut outsider = legacy();
    let outside = json!({"x":241,"z":210});
    for path in [
        "/forest/spawn",
        "/forest/exits/0/edge",
        "/forest/npcs/0/at",
        "/forest/patrols/0/route/0",
        "/forest/scenery/0/at",
        "/forest/obstacles/0/Rect/max",
        "/forest/obstacles/6/Disc/center",
    ] {
        let old = outsider.pointer_mut(path).unwrap().take();
        *outsider.pointer_mut(path).unwrap() = outside.clone();
        assert!(
            World::from_json(&serde_json::to_vec(&outsider).unwrap()).is_err(),
            "{path}"
        );
        *outsider.pointer_mut(path).unwrap() = old;
    }
    let mut modern: Value =
        serde_json::from_slice(&PackFormat::Json.convert(STARTER_PACK).unwrap()).unwrap();
    assert!(modern["town"].get("radius").is_none());
    modern["town"]["radius"] = json!(480);
    assert!(World::from_json(&serde_json::to_vec(&modern).unwrap()).is_err());
    modern["town"].as_object_mut().unwrap().remove("radius");
    modern["town"]["scenery"][0]["at"] = outside;
    assert!(World::from_json(&serde_json::to_vec(&modern).unwrap()).is_err());
}

#[test]
fn the_atlas_and_simulation_agree_at_every_boundary() {
    let world = World::builtin().unwrap();
    let map = world.atlas();
    for zone in Zone::ALL {
        let area = world.zone(zone);
        let bound = if zone.is_wilderness() { 480 } else { 240 };
        assert_eq!(area.radius(), bound);
        assert_eq!(map.radius(zone), bound);
        for gate in &area.exits {
            let far = gate.edge.x.abs().max(gate.edge.z.abs());
            assert_eq!(far, bound - 5, "{zone:?} to {:?}", gate.to);
            assert!(area.traversable(gate.at, gate.edge));
        }
        let mut sim = Simulation::new(&world, zone);
        let id = Uuid::now_v7();
        assert!(sim.enter(id, area.spawn));
        for point in [
            Point {
                x: -bound - 1,
                z: 0,
            },
            Point { x: bound + 1, z: 0 },
            Point {
                x: 0,
                z: -bound - 1,
            },
            Point { x: 0, z: bound + 1 },
        ] {
            assert!(!area.walkable(point));
            assert_eq!(area.approach(area.spawn, point), None);
            assert!(!sim.move_to(id, point));
            assert!(!sim.enter(Uuid::now_v7(), point));
        }
    }
}

#[test]
fn steering_can_cross_the_old_border_and_stops_at_the_new_one() {
    let world = World::builtin().unwrap();
    let mut sim = Simulation::new(&world, Zone::Forest);
    let id = Uuid::now_v7();
    let mut at = Point { x: 0, z: 235 };
    assert!(sim.enter(id, at));
    for _ in 0..60 {
        assert!(sim.steer(id, Point { x: 0, z: 100 }));
        if let Some(position) = sim.tick().actors.first() {
            at = position.at;
            assert!(at.within(480));
        }
    }
    assert_eq!(at, Point { x: 0, z: 480 });
}
