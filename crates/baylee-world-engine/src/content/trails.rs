//! A reciprocal pair of gates defines both directions. Arrivals land at
//! the interaction point, safely outside the return crossing.

use super::{ContentError, Exit, Package, Point, World, Zone, ZoneSpec};
use baylee_world_protocol::{REACH, RegionMap, near, rpg};

const CROSSING: i64 = Exit::CROSSING;

impl Package {
    pub(super) fn take_zone(&mut self, zone: Zone) -> Option<ZoneSpec> {
        match zone {
            Zone::Town => Some(std::mem::take(&mut self.town)),
            Zone::Forest => Some(std::mem::take(&mut self.forest)),
            Zone::Dungeon => self.dungeon.take(),
            Zone::Meadow => self.meadow.take(),
            Zone::Fen => self.fen.take(),
            Zone::Ridge => self.ridge.take(),
            Zone::Capital => self.capital.take(),
            Zone::Harbor => self.harbor.take(),
            Zone::Frost => self.frost.take(),
            Zone::Gorge => self.gorge.take(),
            Zone::Bloom => self.bloom.take(),
            Zone::Summit => self.summit.take(),
        }
    }

    pub(super) fn prepare_trails(&mut self) -> Result<&'static [Zone], ContentError> {
        let invalid = |reason| ContentError::Invalid {
            zone: Zone::Dungeon,
            id: 0,
            reason,
        };
        match self.version {
            1 => {
                if self.dungeon.is_some()
                    || !self.town.exits.is_empty()
                    || !self.forest.exits.is_empty()
                {
                    return Err(invalid("multiple gates and dungeons require version 2"));
                }
                for (area, to) in [
                    (&mut self.town, Zone::Forest),
                    (&mut self.forest, Zone::Town),
                ] {
                    area.exits.push(Exit {
                        at: area.exit,
                        to,
                        edge: area.exit,
                    });
                }
                Ok(&[Zone::Town, Zone::Forest])
            }
            2 => Ok(&[Zone::Town, Zone::Forest, Zone::Dungeon]),
            3 => Ok(&[
                Zone::Town,
                Zone::Forest,
                Zone::Dungeon,
                Zone::Meadow,
                Zone::Fen,
                Zone::Ridge,
                Zone::Capital,
                Zone::Harbor,
            ]),
            4 => Ok(&Zone::ALL),
            other => Err(ContentError::Version(other)),
        }
    }
}

impl World {
    /// Project the complete pack's routes and difficulty for the public map.
    /// This includes respawning enemies and excludes positions and rewards.
    /// The coordinator can retain the result for this pack's lifetime.
    #[must_use]
    pub fn atlas(&self) -> RegionMap {
        let regions = self.regions().iter().copied();
        let roads = regions.clone().flat_map(|from| {
            self.zone(from)
                .exits
                .iter()
                .map(move |gate| (from, gate.to))
        });
        let levels = regions.clone().flat_map(|zone| {
            self.zone(zone).npcs.iter().filter_map(move |npc| {
                let loot = self.loot(npc.id)?;
                let level = loot
                    .level
                    .unwrap_or_else(|| rpg::enemy_level(self.tier(npc.id)));
                Some((zone, level))
            })
        });
        RegionMap::new(roads)
            .with_levels(levels)
            .with_waypoints(regions.map(|zone| (zone, self.waypoint(zone))))
    }

    /// One shared landmark a short walk from the safe spawn. Keep it
    /// reachable in a single step and clear of residents and crossings.
    /// A narrow legacy district can always use its checked spawn itself.
    #[must_use]
    pub fn waypoint(&self, zone: Zone) -> Point {
        let area = self.zone(zone);
        let spawn = area.spawn;
        [
            (18, 0),
            (-18, 0),
            (0, 18),
            (0, -18),
            (13, 13),
            (-13, -13),
            (13, -13),
            (-13, 13),
        ]
        .into_iter()
        .map(|(x, z)| Point {
            x: spawn.x + x,
            z: spawn.z + z,
        })
        .find(|&at| {
            area.traversable(spawn, at)
                && area
                    .exits
                    .iter()
                    .all(|exit| !exit.at_crossing(at) && at.distance_squared(exit.at) >= 100)
                && area
                    .npcs
                    .iter()
                    .all(|npc| at.distance_squared(npc.at) >= 100)
        })
        .unwrap_or(spawn)
    }

    /// Arrival at the opposite end of an authored trail. Version 1 used
    /// the destination's spawn rather than a reciprocal entrance.
    pub fn landing(&self, from: Zone, to: Zone) -> Option<Point> {
        let area = self.zone(to);
        area.exits.iter().find(|exit| exit.to == from).map(|exit| {
            if self.regions().len() == 2 {
                area.spawn
            } else {
                exit.at
            }
        })
    }

    pub(super) fn validate_trails(&self) -> Result<(), ContentError> {
        for &zone in self.regions() {
            let invalid = |reason| ContentError::Invalid {
                zone,
                id: 0,
                reason,
            };
            let area = self.zone(zone);
            if area.exits.len() >= self.regions().len()
                || area.exits.first().is_none_or(|gate| gate.at != area.exit)
            {
                return Err(invalid(
                    "expected a primary gate and at most one gate per neighbour",
                ));
            }
            for (i, gate) in area.exits.iter().enumerate() {
                if gate.to == zone || self.landing(zone, gate.to).is_none() {
                    return Err(invalid("missing return gate in neighbouring region"));
                }
                if self
                    .navigation(zone)
                    .route(area, area.spawn, gate.at)
                    .is_none()
                    || !area.traversable(gate.at, gate.edge)
                {
                    return Err(invalid(
                        "spawn, gate or trail edge obstructed or disconnected",
                    ));
                }
                if self.regions().len() > 2
                    && (gate.at.distance_squared(gate.edge) <= CROSSING.pow(2)
                        || area.spawn.distance_squared(gate.edge) <= CROSSING.pow(2))
                {
                    return Err(invalid("a trail edge overlaps an arrival point"));
                }
                if area.exits[..i].iter().any(|other| {
                    other.to == gate.to
                        || other.at.distance_squared(gate.at) <= (2 * i64::from(REACH)).pow(2)
                        || other.edge.distance_squared(gate.edge) <= (2 * CROSSING).pow(2)
                        || other.edge.distance_squared(gate.at) <= CROSSING.pow(2)
                        || gate.edge.distance_squared(other.at) <= CROSSING.pow(2)
                }) {
                    return Err(invalid("duplicate destination or overlapping gates"));
                }
            }
        }
        // Two pairs of reciprocal gates can still form disjoint islands.
        // Every leased zone must be reachable on foot from a new hero's town.
        let atlas = self.atlas();
        if let Some(&zone) = self
            .regions()
            .iter()
            .find(|&&zone| zone != Zone::Town && atlas.next(Zone::Town, zone).is_none())
        {
            return Err(ContentError::Invalid {
                zone,
                id: 0,
                reason: "region unreachable from starting town",
            });
        }
        Ok(())
    }
}

impl ZoneSpec {
    /// Only a compact entrance accepts explicit Travel. Long roads
    /// require the worker to observe an actual crossing at the far end.
    pub fn gate(&self, at: Point) -> Option<Zone> {
        self.exits
            .iter()
            .find(|gate| {
                gate.trail_end() == gate.at && near(at, gate.at) && self.traversable(at, gate.at)
            })
            .map(|gate| gate.to)
    }

    /// The first accepted step into a crossing requests a handoff. Being
    /// stationary there, or walking out after a refusal, cannot retrigger it.
    pub fn crossing(&self, from: Point, at: Point) -> Option<Zone> {
        if !from.within(self.radius()) || !at.within(self.radius()) {
            return None;
        }
        self.exits
            .iter()
            .find(|gate| {
                gate.at != gate.edge
                    && !gate.at_crossing(from)
                    && gate.at_crossing(at)
                    && self.traversable(at, gate.edge)
            })
            .map(|gate| gate.to)
    }
}
