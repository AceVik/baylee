//! Fenced inbound movement and explicit enter/leave on area and lease changes.
use baylee_realm_store::Error;
use baylee_world_engine::{PATROL_STEP, WALK_STEP, walk_step_bound};
use baylee_world_protocol::{
    Event, NpcPosition, Point, Position, RealmOut, WorkerDown, WorkerUp, Zone,
};
use tokio::time::Instant;
use tracing::{info, warn};
use uuid::Uuid;

use crate::assignment::Lease;
use crate::player::Refusal;
use crate::realm::Realm;

pub(super) struct WalkSpeed {
    applied: u8,
    pending: Option<(u64, u8)>,
}

impl WalkSpeed {
    fn new(applied: u8) -> Self {
        Self {
            applied,
            pending: None,
        }
    }

    fn request(&mut self, revision: u64, desired: u8) -> bool {
        if self.pending.is_some() || self.applied == desired {
            return false;
        }
        self.pending = Some((revision, desired));
        true
    }

    fn confirm(&mut self, revision: u64) -> bool {
        let Some((_, speed)) = self.pending.filter(|&(sent, _)| sent == revision) else {
            return false;
        };
        self.applied = speed;
        self.pending = None;
        true
    }
}

impl Realm<'_> {
    pub async fn worker(
        &mut self,
        worker: Uuid,
        packet: WorkerUp,
        now: Instant,
    ) -> Result<(), Error> {
        match packet {
            WorkerUp::Hello { capacity, content } => {
                if content != self.world.digest() || !self.assignments.admit(worker, capacity, now)
                {
                    warn!(%worker,"ignoring incompatible or duplicate zone offer");
                    return Ok(());
                }
                self.redistribute(now);
            }
            WorkerUp::Heartbeat => {
                if self.assignments.pulse(worker, now) {
                    self.out.push(RealmOut::Worker {
                        worker,
                        message: WorkerDown::Heartbeat,
                    });
                }
            }
            WorkerUp::Frame {
                zone,
                epoch,
                actors,
                npcs,
            } => {
                if self.assignments.owns(zone, Lease { worker, epoch }, now) {
                    for (session, to) in self.motion(zone, actors, npcs) {
                        match self.travel(session, to, now).await {
                            Ok(()) => {}
                            Err(Refusal::Intent(reason)) => self.notify(session, reason),
                            Err(Refusal::Storage(error)) => return Err(error),
                        }
                    }
                    self.react(zone, now).await?;
                    self.track_followers(zone, now);
                }
            }
            WorkerUp::WalkSpeedApplied {
                zone,
                epoch,
                id,
                revision,
            } => {
                if self.assignments.owns(zone, Lease { worker, epoch }, now)
                    && let Some(session) = self.session_for(id)
                    && self.players[&session].c.zone == zone
                    && let Some(speed) = self.walk_speeds.get_mut(&session)
                    && speed.confirm(revision)
                {
                    self.sync_walk_speed(session);
                }
            }
        }
        Ok(())
    }

    pub fn redistribute(&mut self, now: Instant) {
        let changes = self.assignments.rebalance(now);
        // Release all outgoing slots before sending a replacement lease.
        // A worker can be full even when its final assignment fits.
        for change in &changes {
            let zone = change.zone;
            if let Some(Lease { worker, epoch }) = change.from {
                self.out.push(RealmOut::Worker {
                    worker,
                    message: WorkerDown::Revoke { zone, epoch },
                });
            }
        }
        for change in changes {
            let zone = change.zone;
            for npc in &self.world.zone(zone).npcs {
                self.positions.remove(&npc.id);
            }
            if let Some(Lease { worker, epoch }) = change.to {
                info!(?zone,%worker,epoch,"zone assigned");
                self.out.push(RealmOut::Worker {
                    worker,
                    message: WorkerDown::Assign { zone, epoch },
                });
                let sessions: Vec<_> = self
                    .players
                    .iter()
                    .filter_map(|(&session, p)| (p.c.zone == zone && !p.busy).then_some(session))
                    .collect();
                for session in sessions {
                    self.enter_zone(session);
                }
            } else {
                warn!(?zone, "zone paused until an eligible worker connects");
            }
            self.refresh_zone(zone);
        }
    }

    pub(super) fn enter_zone(&mut self, session: Uuid) {
        if let Some(order) = self.follows.get_mut(&session) {
            order.destination = None;
        }
        let c = &self.players[&session].c;
        let zone = c.zone;
        self.walk_speeds.remove(&session);
        if let Some(Lease { worker, epoch }) = self.assignments.get(zone) {
            let speed_percent = c.effects().speed_percent;
            self.walk_speeds
                .insert(session, WalkSpeed::new(speed_percent));
            self.out.push(RealmOut::Worker {
                worker,
                message: WorkerDown::Enter {
                    zone,
                    epoch,
                    id: c.id,
                    at: c.at,
                    speed_percent,
                },
            });
        }
    }

    /// During a transfer the committed character already belongs to the
    /// destination. Always revoke movement on the source worker first.
    pub(super) fn leave_zone(&mut self, session: Uuid, zone: Zone) {
        self.end_follows(session);
        self.walk_speeds.remove(&session);
        if let Some(Lease { worker, epoch }) = self.assignments.get(zone) {
            self.out.push(RealmOut::Worker {
                worker,
                message: WorkerDown::Leave {
                    zone,
                    epoch,
                    id: self.players[&session].c.id,
                },
            });
        }
    }

    /// Keep validating frames at the last acknowledged speed until the
    /// worker has finished sending frames generated before the change.
    pub(super) fn sync_walk_speed(&mut self, session: Uuid) {
        let c = &self.players[&session].c;
        let speed_percent = c.effects().speed_percent;
        if let Some(Lease { worker, epoch }) = self.assignments.get(c.zone)
            && let Some(speed) = self.walk_speeds.get_mut(&session)
            && speed.request(c.revision, speed_percent)
        {
            self.out.push(RealmOut::Worker {
                worker,
                message: WorkerDown::WalkSpeed {
                    zone: c.zone,
                    epoch,
                    id: c.id,
                    speed_percent,
                    revision: c.revision,
                },
            });
        }
    }

    /// Cancel an already queued destination on the worker before a modal
    /// conversation or ready check takes over the player's controls.
    pub(super) fn stop_walk(&mut self, session: Uuid) {
        self.follows.remove(&session);
        self.brake(session);
    }

    pub(super) fn brake(&mut self, session: Uuid) {
        let c = &self.players[&session].c;
        if let Some(Lease { worker, epoch }) = self.assignments.get(c.zone) {
            self.out.push(RealmOut::Worker {
                worker,
                message: WorkerDown::Steer {
                    zone: c.zone,
                    epoch,
                    id: c.id,
                    direction: Point::default(),
                },
            });
        }
    }

    fn motion(
        &mut self,
        zone: Zone,
        actors: Vec<Position>,
        npcs: Vec<NpcPosition>,
    ) -> Vec<(Uuid, Zone)> {
        let mut crossings = Vec::new();
        let area = self.world.zone(zone);
        if actors.len() > baylee_world_protocol::ZONE_LIMIT || npcs.len() > area.npcs.len() {
            return crossings;
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut changed = Vec::new();
        for pos in actors {
            if !seen.insert(pos.id) {
                continue;
            }
            let Some(session) = self.session_for(pos.id) else {
                continue;
            };
            let Some(p) = self
                .players
                .get_mut(&session)
                .filter(|p| !p.busy && p.c.zone == zone)
            else {
                continue;
            };
            let Some(speed) = self.walk_speeds.get(&session) else {
                continue;
            };
            if p.c.at == pos.at || !valid_step(area, p.c.at, pos.at, walk_step_bound(speed.applied))
            {
                continue;
            }
            if let Some(to) = area.crossing(p.c.at, pos.at) {
                crossings.push((session, to));
            }
            p.c.at = pos.at;
            p.dirty = true;
            changed.push(pos);
        }
        let mut moved = Vec::new();
        let mut seen_npcs = std::collections::BTreeSet::new();
        for pos in npcs {
            if !seen_npcs.insert(pos.id) {
                continue;
            }
            let Some(npc) = area.npcs.iter().find(|n| n.id == pos.id) else {
                continue;
            };
            let before = self.positions.get(&pos.id).copied().unwrap_or(npc.at);
            // A final pursuit frame may already be in flight when an enemy
            // returns to patrol. Only aggressive templates may move this fast.
            let speed = if npc.disposition == baylee_world_protocol::Disposition::Aggressive {
                WALK_STEP
            } else if area.patrols(pos.id) {
                PATROL_STEP
            } else {
                continue;
            };
            if before == pos.at || !valid_step(area, before, pos.at, speed) {
                continue;
            }
            self.positions.insert(pos.id, pos.at);
            // Keep validating the worker's continuous patrol while an enemy
            // is hidden. The first visible position arrives with its snapshot.
            if self.available(pos.id) {
                moved.push(pos);
            }
        }
        if changed.is_empty() && moved.is_empty() {
            return crossings;
        }
        let event = Event::Motion {
            zone,
            actors: changed,
            npcs: moved,
        };
        for (&session, p) in &self.players {
            if p.c.zone == zone {
                self.out.push(RealmOut::Player {
                    session,
                    event: event.clone(),
                });
            }
        }
        crossings
    }
}

fn valid_step(area: &baylee_world_engine::ZoneSpec, from: Point, to: Point, bound: u16) -> bool {
    // Both endpoints must fit the loaded pack. A legacy outdoor map can
    // have smaller bounds than the same region on a newer realm.
    from.distance_squared(to) <= i64::from(bound).pow(2) && area.traversable(from, to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_engine::World;

    #[test]
    fn old_outdoor_boundaries_only_open_with_the_new_pack() {
        let current = World::builtin().unwrap();
        let legacy = World::from_json(include_bytes!(
            "../../baylee-world-engine/content/sonnenhain.json"
        ))
        .unwrap();
        let from = Point {
            x: 0,
            z: -Point::COMPACT,
        };
        let to = Point {
            x: 0,
            z: from.z - 1,
        };
        assert!(valid_step(current.zone(Zone::Forest), from, to, WALK_STEP));
        assert!(!valid_step(legacy.zone(Zone::Forest), from, to, WALK_STEP));
        assert!(!valid_step(current.zone(Zone::Town), from, to, WALK_STEP));
        assert!(!valid_step(
            current.zone(Zone::Dungeon),
            from,
            to,
            WALK_STEP
        ));
    }

    #[test]
    fn the_realm_preserves_the_previous_step_limit_until_the_worker_applies_a_change() {
        let world = World::builtin().unwrap();
        let area = world.zone(Zone::Town);
        let from = area.spawn;
        let boosted = Point {
            x: from.x,
            z: from.z + 6,
        };
        let mut speed = WalkSpeed::new(20);
        assert!(speed.request(8, 0));
        assert!(!speed.request(9, 10));
        assert!(!speed.confirm(7));
        assert!(valid_step(
            area,
            from,
            boosted,
            walk_step_bound(speed.applied)
        ));
        assert!(speed.confirm(8));
        assert!(!valid_step(
            area,
            from,
            boosted,
            walk_step_bound(speed.applied)
        ));
        assert!(speed.request(9, 10));
        assert!(speed.confirm(9));
        assert!(valid_step(
            area,
            from,
            boosted,
            walk_step_bound(speed.applied)
        ));
    }
}
