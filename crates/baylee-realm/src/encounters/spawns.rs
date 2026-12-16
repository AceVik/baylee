//! A single visibility check covers player input, snapshots and worker deltas.
//! Unavailability belongs to the realm and survives a worker handoff.
use crate::realm::Reservation;
use baylee_realm_store::{EnemyClaim, Error};
use baylee_world_engine::Loot;
use baylee_world_protocol::{Outcome, Point};
use std::{collections::BTreeMap, time::Duration};
use tokio::time::Instant;
use uuid::Uuid;

enum Hidden {
    Fighting(Option<Point>),
    Until(Instant),
}

#[derive(Default)]
pub(crate) struct Spawns(BTreeMap<u16, Hidden>);

impl Spawns {
    pub fn recover(
        pending: &mut BTreeMap<Uuid, Reservation>,
        claims: Vec<EnemyClaim>,
        now: Instant,
    ) -> Result<Self, Error> {
        let mut spawns = Self::default();
        for claim in claims {
            match claim {
                EnemyClaim::Fighting { encounter, loot } => {
                    let reservation = pending.get_mut(&encounter).ok_or(Error::Corrupt)?;
                    if reservation.duel
                        || reservation.loot.is_some()
                        || !loot.valid()
                        || !loot.enemies().all(|id| spawns.available(id))
                    {
                        return Err(Error::Corrupt);
                    }
                    reservation.loot = Some(loot);
                    spawns.engage(loot, &BTreeMap::new());
                }
                EnemyClaim::Respawning { enemy, remaining } => {
                    let until = now.checked_add(remaining).ok_or(Error::Corrupt)?;
                    if spawns.0.insert(enemy, Hidden::Until(until)).is_some() {
                        return Err(Error::Corrupt);
                    }
                }
            }
        }
        Ok(spawns)
    }

    pub fn available(&self, id: u16) -> bool {
        !self.0.contains_key(&id)
    }

    /// Keep a patrol's contact point stable for observers. Only the primary's
    /// drop site is durable. After recovery other seats use their authored site.
    pub fn site(&self, id: u16) -> Option<Point> {
        match self.0.get(&id) {
            Some(Hidden::Fighting(at)) => *at,
            _ => None,
        }
    }

    pub fn engage(&mut self, loot: Loot, positions: &BTreeMap<u16, Point>) {
        for id in loot.enemies() {
            let at = if id == loot.id {
                loot.site
            } else {
                positions.get(&id).copied()
            };
            self.0.insert(id, Hidden::Fighting(at));
        }
    }

    pub fn finish(&mut self, loot: Loot, result: Outcome, now: Instant) {
        match result {
            Outcome::Active => {}
            Outcome::Victory => {
                let until = now + Duration::from_secs(u64::from(loot.respawn_secs));
                for id in loot.enemies() {
                    self.0.insert(id, Hidden::Until(until));
                }
            }
            Outcome::Defeat | Outcome::Draw | Outcome::Aborted => {
                for id in loot.enemies() {
                    self.0.remove(&id);
                }
            }
        }
    }

    pub fn respawn(&mut self, now: Instant) -> Vec<u16> {
        self.0
            .extract_if(
                ..,
                |_, hidden| matches!(hidden, Hidden::Until(until) if *until <= now),
            )
            .map(|(id, _)| id)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recovered_team_stays_hidden_until_the_victory_deadline() {
        let now = Instant::now();
        let encounter = Uuid::now_v7();
        let loot = Loot {
            respawn_secs: 120,
            site: Some(Point { x: 4, z: 8 }),
            reinforcements: [12, 3, 21],
            ..Loot::standard(24)
        };
        let mut pending = BTreeMap::from([(
            encounter,
            Reservation {
                owners: vec!["a".repeat(64)],
                duel: false,
                check_at: now,
                loot: None,
            },
        )]);
        let mut spawns = Spawns::recover(
            &mut pending,
            vec![
                EnemyClaim::Fighting { encounter, loot },
                EnemyClaim::Respawning {
                    enemy: 7,
                    remaining: Duration::from_secs(8),
                },
            ],
            now,
        )
        .unwrap();
        assert_eq!(pending[&encounter].loot, Some(loot));
        assert_eq!(spawns.site(24), loot.site);
        assert_eq!(spawns.site(12), None);
        assert!(loot.enemies().all(|id| !spawns.available(id)));
        assert!(!spawns.available(7));
        let settled = now + Duration::from_mins(15);
        assert_eq!(spawns.respawn(settled), [7]);
        assert!(spawns.available(7));
        assert!(loot.enemies().all(|id| !spawns.available(id)));
        spawns.finish(loot, Outcome::Victory, settled);
        assert_eq!(spawns.site(24), None);
        assert!(
            spawns
                .respawn(settled + Duration::from_secs(119))
                .is_empty()
        );
        assert_eq!(
            spawns.respawn(settled + Duration::from_secs(120)),
            [3, 12, 21, 24]
        );
        assert!(loot.enemies().all(|id| spawns.available(id)));
    }

    #[test]
    fn only_a_victory_delays_the_next_challenge() {
        let mut spawns = Spawns::default();
        let now = Instant::now();
        let loot = Loot {
            site: Some(Point { x: 3, z: 5 }),
            reinforcements: [11, 0, 0],
            ..Loot::standard(7)
        };
        let contact = Point { x: 8, z: 11 };
        let mut positions = BTreeMap::new();
        for result in [Outcome::Defeat, Outcome::Draw, Outcome::Aborted] {
            positions.insert(11, contact);
            spawns.engage(loot, &positions);
            positions.clear();
            spawns.finish(loot, Outcome::Active, now);
            assert!(loot.enemies().all(|id| !spawns.available(id)));
            assert_eq!(spawns.site(7), loot.site);
            assert_eq!(spawns.site(11), Some(contact));
            spawns.finish(loot, result, now);
            assert!(loot.enemies().all(|id| spawns.available(id)));
            assert_eq!(spawns.site(11), None);
        }
    }

    #[test]
    fn recovered_reinforcements_cannot_belong_to_another_fight_or_cooldown() {
        let now = Instant::now();
        let one = Uuid::now_v7();
        let two = Uuid::now_v7();
        let first = EnemyClaim::Fighting {
            encounter: one,
            loot: Loot {
                reinforcements: [3, 0, 0],
                ..Loot::standard(2)
            },
        };
        for conflict in [
            EnemyClaim::Fighting {
                encounter: two,
                loot: Loot::standard(3),
            },
            EnemyClaim::Respawning {
                enemy: 3,
                remaining: Duration::from_secs(1),
            },
        ] {
            let mut pending = BTreeMap::from([(one, "a"), (two, "b")].map(|(id, owner)| {
                (
                    id,
                    Reservation {
                        owners: vec![owner.repeat(64)],
                        duel: false,
                        check_at: now,
                        loot: None,
                    },
                )
            }));
            assert!(matches!(
                Spawns::recover(&mut pending, vec![first, conflict], now),
                Err(Error::Corrupt)
            ));
        }
    }
}
