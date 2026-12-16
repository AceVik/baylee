//! The realm picks targets from accepted positions. A worker only follows
//! those targets. It cannot request a fight or see a private conversation.
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

use baylee_realm_store::Error;
use baylee_world_engine::ZoneSpec;
use baylee_world_protocol::{
    Disposition, NpcOrder, Point, RealmOut, WorkerDown, Zone, rpg::MAX_AGGRO_PERCENT,
};
use tokio::time::Instant;
use uuid::Uuid;

use crate::{player::Refusal, realm::Realm};

const SIGHT: i64 = 40;
const PURSUIT: i64 = 75;
const LEASH: i64 = 95;
const CONTACT: i64 = 14;
const RECOVERY: Duration = Duration::from_secs(12);

#[cfg(test)]
mod tests;

#[derive(Clone, Copy)]
struct Traveller {
    session: Uuid,
    actor: Uuid,
    at: Point,
    aggro_percent: u8,
}

impl Traveller {
    fn within_enemy_radius(&self, from: Point, radius: i64) -> bool {
        let percent = 100 - i64::from(self.aggro_percent.min(MAX_AGGRO_PERCENT));
        from.distance_squared(self.at) * 100_i64.pow(2) <= (radius * percent).pow(2)
    }
}

#[derive(Clone, Copy)]
struct Chase {
    target: Uuid,
    origin: Point,
}

#[derive(Default)]
pub(super) struct Behaviour {
    grace: BTreeMap<Uuid, Instant>,
    chases: BTreeMap<u16, Chase>,
    returning: BTreeMap<u16, Point>,
    sent: BTreeMap<Zone, (u64, Vec<NpcOrder>)>,
}

impl Behaviour {
    pub fn forget(&mut self, session: Uuid) {
        self.grace.remove(&session);
        self.chases.retain(|id, chase| {
            if chase.target == session {
                self.returning.insert(*id, chase.origin);
                return false;
            }
            true
        });
    }

    pub fn recover(&mut self, session: Uuid, now: Instant) {
        self.grace.insert(session, now + RECOVERY);
    }

    fn target(
        &mut self,
        id: u16,
        at: Point,
        area: &ZoneSpec,
        visitors: &[Traveller],
    ) -> Option<Traveller> {
        if let Some(&origin) = self.returning.get(&id) {
            // A movement frame may already have been in flight at acquisition.
            if at.distance_squared(origin) > CONTACT.pow(2) {
                return None;
            }
            self.returning.remove(&id);
        }
        if let Some(&chase) = self.chases.get(&id) {
            if let Some(target) = visitors.iter().find(|p| p.session == chase.target)
                && target.within_enemy_radius(at, PURSUIT)
                && chase.origin.distance_squared(target.at) <= LEASH.pow(2)
                && area.traversable(at, target.at)
            {
                return Some(*target);
            }
            self.chases.remove(&id);
            self.returning.insert(id, chase.origin);
            // Return to the suspended patrol before reacquiring beyond its leash.
            return None;
        }
        let target = visitors
            .iter()
            .filter(|p| p.within_enemy_radius(at, SIGHT) && area.traversable(at, p.at))
            .min_by_key(|p| (at.distance_squared(p.at), p.actor))?;
        self.chases.insert(
            id,
            Chase {
                target: target.session,
                origin: at,
            },
        );
        Some(*target)
    }
}

impl Realm<'_> {
    fn audience(&mut self, zone: Zone, now: Instant) -> (BTreeSet<u16>, Vec<Traveller>) {
        let mut held = BTreeSet::new();
        let mut visitors = Vec::new();
        for (&session, player) in &self.players {
            if player.c.zone != zone || player.busy {
                continue;
            }
            if let Some(id) = self.stories.speaker(session) {
                if self.nearby(&player.c, id).is_ok() {
                    held.insert(id);
                    continue;
                }
                self.stories.end_dialogue(session, id);
            }
            if let Some(check) = self.groups.proposed(session) {
                held.insert(check.enemy);
                // Give a party time to withdraw even after a late refusal.
                if self
                    .world
                    .npc(check.enemy)
                    .is_some_and(|(_, npc)| npc.disposition == Disposition::Aggressive)
                {
                    self.behaviour.recover(session, now);
                }
                continue;
            }
            if self
                .behaviour
                .grace
                .get(&session)
                .is_none_or(|until| *until <= now)
            {
                visitors.push(Traveller {
                    session,
                    actor: player.c.id,
                    at: player.c.at,
                    aggro_percent: player.c.effects().aggro_percent,
                });
            }
        }
        (held, visitors)
    }

    /// Also run on the realm heartbeat, so a stationary enemy next to a
    /// stationary player can acquire them after a respawn or a lease change.
    pub(super) async fn react(&mut self, zone: Zone, now: Instant) -> Result<(), Error> {
        let Some(lease) = self
            .assignments
            .get(zone)
            .filter(|l| self.assignments.owns(zone, *l, now))
        else {
            return Ok(());
        };
        let (held, visitors) = self.audience(zone, now);
        let area = self.world.zone(zone);
        let reset = self
            .behaviour
            .sent
            .get(&zone)
            .is_none_or(|entry| entry.0 != lease.epoch);
        let mut orders = Vec::new();
        let mut contacts = Vec::new();
        for npc in &area.npcs {
            let id = npc.id;
            if reset {
                self.behaviour.chases.remove(&id);
                self.behaviour.returning.remove(&id);
            } else if (held.contains(&id) || !self.available(id))
                && let Some(chase) = self.behaviour.chases.remove(&id)
            {
                self.behaviour.returning.insert(id, chase.origin);
            }
            if held.contains(&id) {
                orders.push(NpcOrder::Hold(id));
            } else if npc.disposition == Disposition::Aggressive && self.available(id) {
                let at = self.positions.get(&id).copied().unwrap_or(npc.at);
                if let Some(target) = self.behaviour.target(id, at, area, &visitors) {
                    if at.distance_squared(target.at) <= CONTACT.pow(2) {
                        orders.push(NpcOrder::Hold(id));
                        contacts.push((target.session, id));
                    } else {
                        orders.push(NpcOrder::Pursue {
                            enemy: id,
                            target: target.actor,
                        });
                    }
                }
            }
        }
        if reset || self.behaviour.sent[&zone].1 != orders {
            tracing::debug!(
                ?zone,
                epoch = lease.epoch,
                orders = orders.len(),
                "updated NPC orders"
            );
            self.behaviour
                .sent
                .insert(zone, (lease.epoch, orders.clone()));
            if !reset || !orders.is_empty() {
                self.out.push(RealmOut::Worker {
                    worker: lease.worker,
                    message: WorkerDown::Orders {
                        zone,
                        epoch: lease.epoch,
                        orders,
                    },
                });
            }
        }
        for (session, enemy) in contacts {
            if self.players[&session].busy || self.groups.proposed(session).is_some() {
                continue;
            }
            match self.ambush(session, enemy, now).await {
                Ok(()) => {
                    tracing::debug!(?zone, enemy, "initiated automatic enemy encounter");
                    if self.groups.proposed(session).is_some() {
                        for &member in self.groups.roster(session) {
                            self.behaviour.recover(member, now);
                        }
                    }
                }
                Err(Refusal::Storage(error)) => return Err(error),
                Err(Refusal::Intent(_)) => self.behaviour.recover(session, now),
            }
        }
        Ok(())
    }
}
