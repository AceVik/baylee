//! A party member is a destination, never a source of client coordinates.
//! Timers follow a hero across both player and gateway reconnects.
use super::{Character, Notice, Player, Realm, Refusal, ResultOf, Zone};
use crate::{behaviour::SIGHT, encounters::Spawns, groups::Groups};
use baylee_world_engine::ZoneSpec;
use baylee_world_protocol::{Disposition, Point, RALLY_COOLDOWN_SECS, near};
use std::{collections::BTreeMap, time::Duration};
use tokio::time::Instant;
use uuid::Uuid;

#[cfg(test)]
mod tests;

#[derive(Default)]
pub(crate) struct Rallies(BTreeMap<Uuid, Instant>);

impl Rallies {
    pub(crate) fn expire(&mut self, now: Instant) {
        self.0.retain(|_, until| now < *until);
    }

    fn record(&mut self, hero: Uuid, now: Instant) {
        self.0
            .insert(hero, now + Duration::from_secs(RALLY_COOLDOWN_SECS));
    }

    fn target(
        &self,
        players: &BTreeMap<Uuid, Player>,
        groups: &Groups,
        session: Uuid,
        hero: Uuid,
        now: Instant,
    ) -> Option<Uuid> {
        let me = players.get(&session)?;
        if me.busy
            || !me.c.zone.is_town()
            || groups.proposed(session).is_some()
            || self.0.get(&me.c.id).is_some_and(|until| now < *until)
        {
            return None;
        }
        groups.roster(session).iter().copied().find(|&id| {
            id != session
                && players.get(&id).is_some_and(|other| {
                    other.c.id == hero
                        && !other.busy
                        && other.c.zone.is_wilderness()
                        && groups.proposed(id).is_none()
                })
        })
    }
}

// Two rings within interaction range, tried in a fixed order. Require a
// direct walk back to the ally without crossing an exit. Never substitute
// the ally's occupied point when there is no safe landing.
fn landing(
    zone: Zone,
    area: &ZoneSpec,
    ally: Point,
    players: &BTreeMap<Uuid, Player>,
    positions: &BTreeMap<u16, Point>,
    spawns: &Spawns,
) -> Option<Point> {
    const CLEARANCE: i64 = 12;
    const BUFFER: i64 = 10;
    [(16, 11), (28, 20)]
        .into_iter()
        .flat_map(|(r, d)| {
            [
                (r, 0),
                (-r, 0),
                (0, r),
                (0, -r),
                (d, d),
                (-d, d),
                (d, -d),
                (-d, -d),
            ]
        })
        .map(|(x, z)| Point {
            x: ally.x + x,
            z: ally.z + z,
        })
        .find(|&at| {
            area.traversable(ally, at)
                && area
                    .exits
                    .iter()
                    .all(|gate| !near(at, gate.edge) && (gate.to.is_town() || !near(at, gate.at)))
                && players
                    .values()
                    .all(|p| p.c.zone != zone || at.distance_squared(p.c.at) >= CLEARANCE.pow(2))
                && area.npcs.iter().all(|npc| {
                    let patrol = positions.get(&npc.id).copied().unwrap_or(npc.at);
                    let distance = at.distance_squared(patrol);
                    // Check the patrol even when hidden. It can become active
                    // between the transfer and the next realm heartbeat.
                    distance >= CLEARANCE.pow(2)
                        && (npc.disposition != Disposition::Aggressive
                            || distance > (SIGHT + BUFFER).pow(2))
                        && spawns
                            .site(npc.id)
                            .is_none_or(|site| at.distance_squared(site) >= CLEARANCE.pow(2))
                })
        })
}

impl Realm<'_> {
    pub(super) async fn rally(&mut self, session: Uuid, hero: Uuid, now: Instant) -> ResultOf<()> {
        let target = self
            .rallies
            .target(&self.players, &self.groups, session, hero, now)
            .ok_or(Notice::RallyUnavailable)?;
        let me = &self.players[&session].c;
        let ally = &self.players[&target].c;
        if self.trade(session).is_some()
            || self.trade(target).is_some()
            || self.behaviour.pursued(target)
            || !self
                .assignments
                .get(me.zone)
                .is_some_and(|lease| self.assignments.owns(me.zone, lease, now))
        {
            return Err(Notice::RallyUnavailable.into());
        }
        let id = me.id;
        let at = landing(
            ally.zone,
            self.world.zone(ally.zone),
            ally.at,
            &self.players,
            &self.positions,
            &self.spawns,
        )
        .ok_or(Notice::RallyUnavailable)?;
        let next = Character {
            at,
            zone: ally.zone,
            portal: None,
            ..me.clone()
        };
        // The ordinary transfer commits the new position and consumes the
        // return portal together, only if capacity and lease checks succeed.
        self.transfer(session, next, now)
            .await
            .map_err(|reason| match reason {
                Refusal::Intent(_) => Refusal::Intent(Notice::RallyUnavailable),
                Refusal::Storage(_) => reason,
            })?;
        self.rallies.record(id, now);
        Ok(())
    }
}
