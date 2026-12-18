//! An assignment is a lease on one authenticated connection and generation.
//! No process name, address or reconnect inherits an old right to simulate.
use baylee_world_protocol::Zone;
use std::collections::BTreeMap;
use std::time::Duration;
use tokio::time::Instant;
use uuid::Uuid;

const LEASE: Duration = Duration::from_secs(8);
const MAX_WORKERS: usize = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Lease {
    pub worker: Uuid,
    pub epoch: u64,
}

pub(super) struct Change {
    pub zone: Zone,
    pub from: Option<Lease>,
    pub to: Option<Lease>,
}

struct Live {
    capacity: usize,
    deadline: Instant,
}

/// A predictable first-fit assignment with minimal moves. Once all
/// regions are on distinct live workers an extra standby changes nothing.
pub(super) struct Assignments {
    regions: &'static [Zone],
    live: BTreeMap<Uuid, Live>,
    owners: BTreeMap<Zone, Lease>,
    generation: u64,
}

impl Assignments {
    pub fn new(regions: &'static [Zone]) -> Self {
        Self {
            regions,
            live: BTreeMap::new(),
            owners: BTreeMap::new(),
            generation: 0,
        }
    }

    pub fn get(&self, zone: Zone) -> Option<Lease> {
        self.owners.get(&zone).copied()
    }
    pub fn ready(&self) -> bool {
        self.owners.len() == self.regions.len()
    }

    pub fn admit(&mut self, worker: Uuid, capacity: u8, now: Instant) -> bool {
        if self.live.len() >= MAX_WORKERS || capacity == 0 || self.live.contains_key(&worker) {
            return false;
        }
        self.live.insert(
            worker,
            Live {
                capacity: usize::from(capacity).min(self.regions.len()),
                deadline: now + LEASE,
            },
        );
        true
    }

    pub fn pulse(&mut self, worker: Uuid, now: Instant) -> bool {
        if let Some(live) = self
            .live
            .get_mut(&worker)
            .filter(|live| live.deadline > now)
        {
            live.deadline = now + LEASE;
            return true;
        }
        false
    }

    pub fn owns(&self, zone: Zone, lease: Lease, now: Instant) -> bool {
        self.get(zone) == Some(lease)
            && self
                .live
                .get(&lease.worker)
                .is_some_and(|w| w.deadline > now)
    }

    /// A recently disconnected worker can still have an assignment until
    /// the next rebalance. Check both leases at the same decision time.
    pub fn can_transfer(&self, from: Zone, to: Zone, now: Instant) -> bool {
        [from, to].into_iter().all(|zone| {
            self.get(zone)
                .is_some_and(|lease| self.owns(zone, lease, now))
        })
    }

    pub fn lost(&mut self, worker: Uuid) {
        self.live.remove(&worker);
    }

    pub fn rebalance(&mut self, now: Instant) -> Vec<Change> {
        self.live.retain(|_, w| w.deadline > now);
        let mut load = BTreeMap::<Uuid, usize>::new();
        let mut changes = Vec::new();
        // Keep still-valid owners ahead of unassigned zones. A single
        // remaining one-slot worker should not evict its own healthy region.
        let mut order = self.regions.to_vec();
        order.sort_by_key(|&z| {
            !self
                .get(z)
                .is_some_and(|l| self.live.contains_key(&l.worker))
        });
        for zone in order {
            let from = self.get(zone);
            let current = from.map(|l| l.worker);
            let next = self
                .live
                .iter()
                .filter(|(id, w)| load.get(*id).copied().unwrap_or(0) < w.capacity)
                .min_by_key(|(id, _)| {
                    (
                        load.get(*id).copied().unwrap_or(0),
                        Some(**id) != current,
                        **id,
                    )
                })
                .map(|(&id, _)| id);
            if let Some(id) = next {
                *load.entry(id).or_default() += 1;
            }
            if next == current {
                continue;
            }
            let to = next.map(|worker| {
                self.generation += 1;
                Lease {
                    worker,
                    epoch: self.generation,
                }
            });
            if let Some(owner) = to {
                self.owners.insert(zone, owner);
            } else {
                self.owners.remove(&zone);
            }
            changes.push(Change { zone, from, to });
        }
        changes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_generations_remain_fenced_after_live_migration_and_failback() {
        let mut a = Assignments::new(&Zone::ALL);
        let now = Instant::now();
        let (first, second) = (Uuid::now_v7(), Uuid::now_v7());
        let all = Zone::ALL.len();
        let capacity = u8::try_from(all).unwrap();
        assert!(a.admit(first, capacity, now));
        assert_eq!(a.rebalance(now).len(), all);
        assert!(a.ready());
        let initial = a.owners.clone();
        assert!(a.admit(second, capacity, now));
        assert_eq!(a.rebalance(now).len(), all / 2);
        assert!(a.rebalance(now).is_empty());
        assert_eq!(a.get(Zone::Forest).unwrap().worker, second);
        let split = a.owners.clone();
        assert!(a.can_transfer(Zone::Town, Zone::Forest, now));
        a.lost(second);
        assert!(!a.can_transfer(Zone::Town, Zone::Forest, now));
        assert!(!a.can_transfer(Zone::Forest, Zone::Town, now));
        assert_eq!(a.rebalance(now).len(), all / 2);
        assert!(a.ready());
        assert!(a.can_transfer(Zone::Forest, Zone::Town, now));
        assert!(!a.can_transfer(Zone::Forest, Zone::Town, now + LEASE));
        for zone in Zone::ALL {
            let restored = a.get(zone).unwrap();
            assert_eq!(restored.worker, first);
            assert!(a.owns(zone, restored, now));
            assert!(!a.owns(zone, restored, now + LEASE));
            if split[&zone].worker == second {
                assert!(!a.owns(zone, initial[&zone], now));
                assert!(!a.owns(zone, split[&zone], now));
            } else {
                assert_eq!(restored, initial[&zone]);
            }
        }
        assert!(!a.pulse(first, now + LEASE));
        assert_eq!(a.rebalance(now + LEASE).len(), all);
        assert!(!a.ready());
    }

    #[test]
    fn capacity_one_retains_its_healthy_region() {
        let mut a = Assignments::new(&[Zone::Town, Zone::Forest]);
        let now = Instant::now();
        let (first, second) = (Uuid::now_v7(), Uuid::now_v7());
        assert!(a.admit(first, 1, now));
        a.rebalance(now);
        assert!(!a.ready());
        assert!(a.admit(second, 1, now));
        a.rebalance(now);
        assert!(a.ready());
        a.lost(first);
        assert_eq!(a.rebalance(now).len(), 1);
        assert_eq!(a.get(Zone::Forest).unwrap().worker, second);
        assert!(a.get(Zone::Town).is_none());
    }

    #[test]
    fn two_partial_workers_cover_a_v2_pack_but_cannot_fail_over_all_three() {
        let mut a = Assignments::new(&[Zone::Town, Zone::Forest, Zone::Dungeon]);
        let now = Instant::now();
        let (first, second) = (Uuid::now_v7(), Uuid::now_v7());
        assert!(a.admit(first, 2, now));
        a.rebalance(now);
        assert!(!a.ready());
        assert!(a.admit(second, 1, now));
        a.rebalance(now);
        assert!(a.ready());
        let vault = a.get(Zone::Dungeon).unwrap();
        assert_eq!(vault.worker, first);
        a.lost(second);
        a.rebalance(now);
        assert!(!a.ready());
        assert!(a.owns(Zone::Dungeon, vault, now));
    }
}
