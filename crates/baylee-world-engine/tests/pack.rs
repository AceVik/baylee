//! A package loads completely or never becomes reachable.

use baylee_world_engine::{ContentError, World};
use baylee_world_protocol::{Point, Zone};
use serde_json::{Value, json};

const SOURCE: &[u8] = include_bytes!("../content/sonnenhain.json");

fn change(change: impl FnOnce(&mut Value)) -> Result<World, ContentError> {
    let mut file: Value = serde_json::from_slice(SOURCE).unwrap();
    change(&mut file);
    World::from_json(&serde_json::to_vec(&file).unwrap())
}

#[test]
fn adding_an_inhabitant_requires_only_authored_data() {
    let builtin = World::builtin().unwrap();
    let same = World::load(std::path::Path::new("content/sonnenhain.json")).unwrap();
    assert_eq!(same.digest(), builtin.digest());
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
fn tiers_are_private_local_enemy_data_and_absence_means_standard() {
    let world = World::builtin().unwrap();
    assert_eq!([world.tier(7), world.tier(8), world.tier(9)], [0, 1, 2]);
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
fn reject_ambiguous_malformed_or_oversized_data() {
    assert!(matches!(
        World::from_json(&vec![0; 524_289]),
        Err(ContentError::TooLarge)
    ));
    assert!(matches!(
        change(|data| data["version"] = json!(2)),
        Err(ContentError::Version(2))
    ));
    assert!(matches!(
        change(|data| data["unknown"] = json!("field")),
        Err(ContentError::Json { .. })
    ));
    assert!(change(|data| data["forest"]["npcs"][1]["id"] = json!(1)).is_err());
    assert!(change(|data| data["town"]["npcs"][0]["appearance"]["style"] = json!(4)).is_err());
    assert!(change(|data| data["town"]["npcs"][0]["voice"] = json!("../bad")).is_err());
    assert!(change(|data| data["forest"]["npcs"][0]["dialogue"]["en"] = json!("")).is_err());
    assert!(change(|data| data["town"]["npcs"][2]["offers"][1]["item"] = json!("Band")).is_err());
    assert!(change(|data| data["town"]["npcs"][2]["offers"][0]["price"] = json!(0)).is_err());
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
