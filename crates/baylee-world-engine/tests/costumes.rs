//! The starter pack doubles as a gallery for world authors.

use baylee_world_engine::{PackFormat, STARTER_PACK, World};
use baylee_world_protocol::{
    Coat, Headdress, Item, NpcCostume, NpcSpecies, People, Shoulders, Zone,
};
use serde_json::Value;

#[test]
fn each_body_plan_has_a_resident_with_a_story_and_an_outfit() {
    let world = World::builtin().unwrap();
    let mut species = Vec::new();
    let mut base = Vec::new();
    let mut coats = Vec::new();
    for zone in Zone::ALL {
        let area = world.zone(zone);
        for npc in &area.npcs {
            assert!(
                area.profiles.iter().any(|p| p.id == npc.id),
                "{}",
                npc.name.en
            );
            species.push(npc.costume.species);
            if npc.costume.species == NpcSpecies::Base {
                base.push(npc.appearance.people);
            }
            coats.push(npc.costume.coat);
        }
    }
    for kind in NpcSpecies::ALL {
        assert!(species.contains(&kind), "missing {kind:?}");
    }
    for people in [People::Human, People::Catfolk, People::Elf, People::Dwarf] {
        assert!(base.contains(&people), "missing {people:?}");
    }
    for coat in Coat::ALL {
        assert!(
            coat == Coat::Auto || coats.contains(&coat),
            "missing {coat:?}"
        );
    }
}

#[test]
fn changing_costume_leaves_stock_challenges_and_quest_links_intact() {
    let dressed = World::builtin().unwrap();
    let mut file: Value =
        serde_json::from_slice(&PackFormat::Json.convert(STARTER_PACK).unwrap()).unwrap();
    for zone in file.as_object_mut().unwrap().values_mut() {
        let Some(npcs) = zone.get_mut("npcs") else {
            continue;
        };
        for npc in npcs.as_array_mut().unwrap() {
            npc.as_object_mut().unwrap().remove("costume");
        }
    }
    let legacy = World::from_json(&serde_json::to_vec(&file).unwrap()).unwrap();
    assert_eq!(legacy.quests(), dressed.quests());
    for zone in Zone::ALL {
        for npc in &dressed.zone(zone).npcs {
            let mut plain = npc.clone();
            plain.costume = NpcCostume::default();
            assert_eq!(legacy.npc(npc.id), Some((zone, &plain)));
            assert_eq!(legacy.tier(npc.id), dressed.tier(npc.id));
            assert_eq!(legacy.loot(npc.id), dressed.loot(npc.id));
        }
    }
}

#[test]
fn the_cantor_and_bellkeeper_still_wear_their_prizes() {
    let world = World::builtin().unwrap();
    let cantor = world.npc(23).unwrap().1;
    let keeper = world.npc(24).unwrap().1;
    assert_eq!(cantor.costume.shoulders, Shoulders::Auto);
    assert_eq!(keeper.costume.head, Headdress::Auto);
    for (npc, prize) in [(cantor, Item::Pauldrons), (keeper, Item::Crown)] {
        assert!(npc.equipped.contains(&prize));
        assert_eq!(world.loot(npc.id).unwrap().gear, Some(prize));
    }
}
