//! A private, single-use trail to the exact spot where this hero left.
//! The client supplies neither endpoint. A failed transfer discards the
//! candidate character without changing the saved route.

use baylee_world_engine::{World, ZoneSpec};
use baylee_world_protocol::{Character, Notice, Point, ReturnPortal, Zone};

/// Taking an ordinary gate or crossing an edge abandons the return route.
pub(crate) fn trail(world: &World, c: &Character, dest: Zone) -> Result<Character, Notice> {
    let at = world.landing(c.zone, dest).ok_or(Notice::Unavailable)?;
    Ok(Character {
        zone: dest,
        at,
        portal: None,
        ..c.clone()
    })
}

// Keep the gate beside the arrival point, out of the way of other arrivals.
// In a narrow custom map the spawn itself is always a valid fallback.
fn doorway(area: &ZoneSpec) -> Point {
    let spawn = area.spawn;
    [(18, 0), (-18, 0), (0, 18), (0, -18), (13, 13), (-13, -13)]
        .into_iter()
        .map(|(x, z)| Point {
            x: spawn.x + x,
            z: spawn.z + z,
        })
        .find(|&at| {
            area.traversable(spawn, at)
                && area.crossing(spawn, at).is_none()
                && area.npcs.iter().all(|n| n.at.distance_squared(at) >= 100)
        })
        .unwrap_or(spawn)
}

fn available(world: &World, place: ReturnPortal) -> bool {
    place.origin != Zone::Town
        && world.regions().contains(&place.origin)
        && world.zone(place.origin).walkable(place.at)
}

/// A pack replacement may have moved the spawn or blocked the old landing.
/// Never substitute a different destination for the recorded origin.
pub(crate) fn restore(world: &World, c: &mut Character) -> bool {
    let Some(place) = c.portal else { return false };
    c.portal = (c.zone == Zone::Town && available(world, place)).then(|| ReturnPortal {
        town: doorway(world.zone(Zone::Town)),
        ..place
    });
    c.portal != Some(place)
}

pub(crate) fn use_portal(world: &World, c: &Character) -> Result<Character, Notice> {
    let town = world.zone(Zone::Town);
    if c.zone == Zone::Town {
        let place = c
            .portal
            .filter(|&p| available(world, p))
            .ok_or(Notice::Unavailable)?;
        if !c.near_portal(place.town) || !town.traversable(c.at, place.town) {
            return Err(Notice::TooFar);
        }
        return Ok(Character {
            zone: place.origin,
            at: place.at,
            portal: None,
            ..c.clone()
        });
    }
    let place = ReturnPortal {
        origin: c.zone,
        at: c.at,
        town: doorway(town),
    };
    if !available(world, place) || !town.walkable(town.spawn) {
        return Err(Notice::Unavailable);
    }
    Ok(Character {
        zone: Zone::Town,
        at: town.spawn,
        portal: Some(place),
        ..c.clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::Appearance;

    fn outside(world: &World, zone: Zone) -> Character {
        let mut hero =
            super::super::create(Appearance::default(), 0, world.zone(Zone::Town).spawn).unwrap();
        hero.zone = zone;
        hero.at = world.zone(zone).spawn;
        hero
    }

    #[test]
    fn recall_and_return_survive_a_checkpoint_then_consume_the_saved_gate() {
        let world = World::builtin().unwrap();
        for zone in Zone::ALL.into_iter().filter(|&z| z != Zone::Town) {
            let away = outside(&world, zone);
            let recalled = use_portal(&world, &away).unwrap();
            assert!(recalled.valid() && recalled.zone == Zone::Town);
            assert_eq!(recalled.at, world.zone(Zone::Town).spawn);
            let encoded = serde_json::to_vec(&recalled).unwrap();
            let mut loaded: Character = serde_json::from_slice(&encoded).unwrap();
            assert!(!restore(&world, &mut loaded));
            let place = loaded.portal.unwrap();
            assert!(loaded.near_portal(place.town));
            assert!(world.zone(Zone::Town).traversable(loaded.at, place.town));
            assert_eq!(use_portal(&world, &loaded).unwrap(), away);
            let walked = trail(&world, &loaded, Zone::Forest).unwrap();
            assert!(walked.valid() && walked.portal.is_none());
            assert!(loaded.portal.is_some());
        }
    }

    #[test]
    fn a_legacy_pack_cannot_reopen_a_portal_beyond_its_edge() {
        let current = World::builtin().unwrap();
        let legacy = World::from_json(include_bytes!(
            "../../../baylee-world-engine/content/sonnenhain.json"
        ))
        .unwrap();
        let mut away = outside(&current, Zone::Forest);
        away.at = Point { x: 0, z: -310 };
        let mut home = use_portal(&current, &away).unwrap();
        assert_eq!(use_portal(&current, &home).unwrap(), away);
        assert_eq!(use_portal(&legacy, &home), Err(Notice::Unavailable));
        assert!(restore(&legacy, &mut home));
        assert!(home.portal.is_none() && home.valid());
    }

    #[test]
    fn town_needs_a_nearby_private_opening_and_pack_edits_cannot_trap_a_hero() {
        let world = World::builtin().unwrap();
        let mut hero = use_portal(&world, &outside(&world, Zone::Dungeon)).unwrap();
        let saved = hero.portal.unwrap();
        hero.at = world.zone(Zone::Town).exit;
        assert!(matches!(use_portal(&world, &hero), Err(Notice::TooFar)));
        assert_eq!(hero.portal, Some(saved));
        hero.portal.as_mut().unwrap().town = hero.at;
        assert!(restore(&world, &mut hero));
        assert_eq!(hero.portal, Some(saved));
        let radius = world.zone(Zone::Dungeon).radius();
        let blocked = (-radius..=radius)
            .map(|x| Point { x, z: 100 })
            .find(|&at| !world.zone(Zone::Dungeon).walkable(at))
            .unwrap();
        hero.portal.as_mut().unwrap().at = blocked;
        hero.at = saved.town;
        assert!(matches!(
            use_portal(&world, &hero),
            Err(Notice::Unavailable)
        ));
        assert!(restore(&world, &mut hero));
        assert!(hero.portal.is_none());
        assert!(matches!(
            use_portal(&world, &hero),
            Err(Notice::Unavailable)
        ));
        assert!(!restore(&world, &mut hero));
    }
}
