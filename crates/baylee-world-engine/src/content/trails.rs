//! A reciprocal pair of gates defines both directions. Arrivals land at
//! the interaction point, safely outside the return crossing.

use super::{ContentError, Exit, Package, Point, World, Zone, ZoneSpec};
use baylee_world_protocol::{REACH, near};

const CROSSING: i64 = 15;

impl Package {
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
            2 if self.dungeon.is_some() => Ok(&Zone::ALL),
            2 => Err(invalid("version 2 requires a dungeon")),
            other => Err(ContentError::Version(other)),
        }
    }
}

impl World {
    /// Arrival at the opposite end of an authored trail. Version 1 used
    /// the destination's spawn rather than a reciprocal entrance.
    pub fn landing(&self, from: Zone, to: Zone) -> Option<Point> {
        let area = self.zone(to);
        area.exits.iter().find(|exit| exit.to == from).map(|exit| {
            if self.regions.len() == 2 {
                area.spawn
            } else {
                exit.at
            }
        })
    }

    pub(super) fn validate_trails(&self) -> Result<(), ContentError> {
        for &zone in self.regions {
            let invalid = |reason| ContentError::Invalid {
                zone,
                id: 0,
                reason,
            };
            let area = self.zone(zone);
            if area.exits.len() >= self.regions.len()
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
                if self.regions.len() > 2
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
        Ok(())
    }
}

impl ZoneSpec {
    /// Explicit Travel uses a gate within reach, with no intervening wall.
    pub fn gate(&self, at: Point) -> Option<Zone> {
        self.exits
            .iter()
            .find(|gate| near(at, gate.at) && self.traversable(at, gate.at))
            .map(|gate| gate.to)
    }

    /// The first accepted step into a crossing requests a handoff. Being
    /// stationary there, or walking out after a refusal, cannot retrigger it.
    pub fn crossing(&self, from: Point, at: Point) -> Option<Zone> {
        self.exits
            .iter()
            .find(|gate| {
                gate.at != gate.edge
                    && from.distance_squared(gate.edge) > CROSSING.pow(2)
                    && at.distance_squared(gate.edge) <= CROSSING.pow(2)
                    && self.traversable(at, gate.edge)
            })
            .map(|gate| gate.to)
    }
}
