//! Fenced inbound movement and explicit enter/leave on area and lease changes.
use baylee_realm_store::Error;
use baylee_world_engine::WALK_STEP;
use baylee_world_protocol::{Event, NpcPosition, Position, RealmOut, WorkerDown, WorkerUp, Zone};
use tokio::time::Instant;
use tracing::{info, warn};
use uuid::Uuid;

use crate::assignment::Lease;
use crate::player::Refusal;
use crate::realm::Realm;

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
                for p in self
                    .players
                    .values()
                    .filter(|p| p.c.zone == zone && !p.busy)
                {
                    self.out.push(RealmOut::Worker {
                        worker,
                        message: WorkerDown::Enter {
                            zone,
                            epoch,
                            id: p.c.id,
                            at: p.c.at,
                        },
                    });
                }
            } else {
                warn!(?zone, "zone paused until an eligible worker connects");
            }
            self.refresh_zone(zone);
        }
    }

    pub fn presence(&mut self, session: Uuid, entering: bool) {
        let c = &self.players[&session].c;
        let zone = c.zone;
        if let Some(Lease { worker, epoch }) = self.assignments.get(zone) {
            let message = if entering {
                WorkerDown::Enter {
                    zone,
                    epoch,
                    id: c.id,
                    at: c.at,
                }
            } else {
                WorkerDown::Leave {
                    zone,
                    epoch,
                    id: c.id,
                }
            };
            self.out.push(RealmOut::Worker { worker, message });
        }
    }

    /// Cancel an already queued destination on the worker before a modal
    /// conversation or ready check takes over the player's controls.
    pub(super) fn stop_walk(&mut self, session: Uuid) {
        let c = &self.players[&session].c;
        if let Some(Lease { worker, epoch }) = self.assignments.get(c.zone) {
            self.out.push(RealmOut::Worker {
                worker,
                message: WorkerDown::Steer {
                    zone: c.zone,
                    epoch,
                    id: c.id,
                    direction: Default::default(),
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
            if p.c.at == pos.at || !valid_step(area, p.c.at, pos.at) {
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
                baylee_world_engine::PATROL_STEP
            } else {
                continue;
            };
            if before == pos.at
                || before.distance_squared(pos.at) > i64::from(speed).pow(2)
                || !valid_step(area, before, pos.at)
            {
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

fn valid_step(
    area: &baylee_world_engine::ZoneSpec,
    from: baylee_world_protocol::Point,
    to: baylee_world_protocol::Point,
) -> bool {
    from.distance_squared(to) <= i64::from(WALK_STEP).pow(2)
        && to.in_bounds()
        && area.traversable(from, to)
}
