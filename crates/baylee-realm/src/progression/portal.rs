//! Roads and party rallies can open new destinations. A waypoint needs
//! a prior visit. A private return restores the exact place of recall.

use baylee_world_engine::World;
use baylee_world_protocol::{Character, Notice, Point, ReturnPortal, Zone};

// Sonnenhain is always available, including on an untouched legacy save.
fn discover(c: &mut Character, zone: Zone) -> bool {
    zone != Zone::Town && c.discover_waypoint(zone)
}

/// Prepare the next checkpoint for any genuine change of region, including
/// a rally. A rejected lease, full worker or failed save discards this copy.
pub(crate) fn arrival(c: &Character, zone: Zone, at: Point) -> Character {
    let mut next = Character {
        zone,
        at,
        portal: None,
        ..c.clone()
    };
    discover(&mut next, c.zone);
    discover(&mut next, zone);
    next
}

/// The realm derives the neighbour from an actual gate or edge crossing.
pub(crate) fn trail(world: &World, c: &Character, dest: Zone) -> Result<Character, Notice> {
    let at = world.landing(c.zone, dest).ok_or(Notice::Unavailable)?;
    Ok(arrival(c, dest, at))
}

/// The only client input is the desired region. Check the owning hero
/// and the loaded pack, then resolve both endpoints on the authority.
pub(crate) fn waypoint(world: &World, c: &Character, dest: Zone) -> Result<Character, Notice> {
    if c.zone == dest
        || !c.has_waypoint(dest)
        || !world.regions().contains(&c.zone)
        || !world.regions().contains(&dest)
    {
        return Err(Notice::Unavailable);
    }
    if !c.zone.is_town() {
        let origin = world.waypoint(c.zone);
        if !c.near_portal(origin) || !world.zone(c.zone).traversable(c.at, origin) {
            return Err(Notice::TooFar);
        }
    }
    Ok(arrival(c, dest, world.waypoint(dest)))
}

fn available(world: &World, place: ReturnPortal) -> bool {
    place.origin != Zone::Town
        && world.regions().contains(&place.origin)
        && world.zone(place.origin).walkable(place.at)
}

/// A pre-waypoint save proves the current visit and possibly a private
/// return route. Upgrade only on entry or after a frozen encounter ends.
pub(crate) fn restore(world: &World, c: &mut Character) -> bool {
    let zone = c.zone;
    let mut changed = discover(c, zone);
    let Some(place) = c.portal else {
        return changed;
    };
    if zone != Zone::Town || !available(world, place) {
        c.portal = None;
        return true;
    }
    changed |= discover(c, place.origin);
    c.portal = Some(ReturnPortal {
        town: world.waypoint(Zone::Town),
        ..place
    });
    changed || c.portal != Some(place)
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
        return Ok(arrival(c, place.origin, place.at));
    }
    let place = ReturnPortal {
        origin: c.zone,
        at: c.at,
        town: world.waypoint(Zone::Town),
    };
    if !available(world, place) || !town.walkable(town.spawn) {
        return Err(Notice::Unavailable);
    }
    let mut next = arrival(c, Zone::Town, town.spawn);
    next.portal = Some(place);
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Appearance, Waypoints};

    fn visitor(world: &World, zone: Zone) -> Character {
        let mut hero =
            super::super::create(Appearance::default(), 0, world.zone(Zone::Town).spawn).unwrap();
        hero.zone = zone;
        hero.at = world.zone(zone).spawn;
        discover(&mut hero, zone);
        hero
    }

    #[test]
    fn roads_and_rallies_unlock_only_the_visited_regions_for_this_hero() {
        let world = World::builtin().unwrap();
        let first = visitor(&world, Zone::Town);
        assert_eq!(
            waypoint(&world, &first, Zone::Forest),
            Err(Notice::Unavailable)
        );
        let forest = trail(&world, &first, Zone::Forest).unwrap();
        let town = trail(&world, &forest, Zone::Town).unwrap();
        assert!(town.has_waypoint(Zone::Forest));
        assert!(!town.has_waypoint(Zone::Dungeon));
        let ally = world.zone(Zone::Summit).spawn;
        let rallied = arrival(&town, Zone::Summit, ally);
        let home = use_portal(&world, &rallied).unwrap();
        assert!(home.has_waypoint(Zone::Summit));
        assert!(!town.has_waypoint(Zone::Summit));
        assert!(!first.has_waypoint(Zone::Forest));
        for unavailable in [Zone::Town, Zone::Dungeon, Zone::Frost] {
            assert_eq!(
                waypoint(&world, &home, unavailable),
                Err(Notice::Unavailable)
            );
        }
        assert_eq!(home.portal.unwrap().at, ally);
        let back = waypoint(&world, &home, Zone::Summit).unwrap();
        assert_eq!(back.at, world.waypoint(Zone::Summit));
        assert!(back.portal.is_none() && back.has_waypoint(Zone::Forest));
        assert!(back.valid());
    }

    #[test]
    fn every_settlement_can_depart_remotely_but_even_the_vault_requires_a_nearby_gate() {
        let world = World::builtin().unwrap();
        for source in Zone::ALL {
            let mut hero = visitor(&world, source);
            let dest = if source == Zone::Town {
                Zone::Dungeon
            } else {
                Zone::Town
            };
            discover(&mut hero, dest);
            let gate = world.waypoint(source);
            let area = world.zone(source);
            hero.at = area
                .npcs
                .iter()
                .map(|npc| npc.at)
                .chain(area.exits.iter().map(|exit| exit.at))
                .max_by_key(|at| at.distance_squared(gate))
                .unwrap();
            assert!(area.walkable(hero.at) && !hero.near_portal(gate));
            if !source.is_town() {
                assert_eq!(waypoint(&world, &hero, dest), Err(Notice::TooFar));
                hero.at = gate;
            }
            let landed = waypoint(&world, &hero, dest).unwrap();
            assert_eq!((landed.zone, landed.at), (dest, world.waypoint(dest)));
            assert!(landed.valid());
        }
    }

    #[test]
    fn pre_waypoint_checkpoints_upgrade_once_without_inventing_a_route() {
        let world = World::builtin().unwrap();
        let mut away = visitor(&world, Zone::Dungeon);
        away.rpg.waypoints = Waypoints::default();
        assert!(restore(&world, &mut away));
        assert!(!restore(&world, &mut away));
        let mut recalled = use_portal(&world, &away).unwrap();
        recalled.rpg.waypoints = Waypoints::default();
        assert!(!recalled.has_waypoint(Zone::Dungeon));
        assert!(restore(&world, &mut recalled));
        assert!(!restore(&world, &mut recalled));
        assert!(recalled.has_waypoint(Zone::Dungeon));
        assert!(!recalled.has_waypoint(Zone::Forest));
        assert_eq!(use_portal(&world, &recalled).unwrap(), away);
    }

    #[test]
    fn recall_and_return_survive_a_checkpoint_then_consume_the_saved_gate() {
        let world = World::builtin().unwrap();
        for zone in Zone::ALL.into_iter().filter(|&z| z != Zone::Town) {
            let away = visitor(&world, zone);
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
        let mut away = visitor(&current, Zone::Forest);
        away.at = Point { x: 0, z: -310 };
        let mut home = use_portal(&current, &away).unwrap();
        assert_eq!(use_portal(&current, &home).unwrap(), away);
        assert_eq!(use_portal(&legacy, &home), Err(Notice::Unavailable));
        assert!(restore(&legacy, &mut home));
        assert!(home.portal.is_none() && home.valid());
        let summit = visitor(&current, Zone::Summit);
        let mut home = use_portal(&current, &summit).unwrap();
        assert_eq!(
            waypoint(&legacy, &home, Zone::Summit),
            Err(Notice::Unavailable)
        );
        assert!(restore(&legacy, &mut home));
        assert!(home.portal.is_none() && home.has_waypoint(Zone::Summit));
        assert!(waypoint(&current, &home, Zone::Summit).is_ok());
    }

    #[test]
    fn town_needs_a_nearby_private_opening_and_pack_edits_cannot_trap_a_hero() {
        let world = World::builtin().unwrap();
        let mut hero = use_portal(&world, &visitor(&world, Zone::Dungeon)).unwrap();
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
