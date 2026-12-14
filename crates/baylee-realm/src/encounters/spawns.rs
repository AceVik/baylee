//! A single visibility check covers player input, snapshots and worker deltas.
//! Unavailability belongs to the realm and survives a worker handoff.
use crate::realm::Reservation;
use baylee_realm_store::{EnemyClaim, Error};
use baylee_world_engine::Loot;
use baylee_world_protocol::Outcome;
use std::{collections::BTreeMap, time::Duration};
use tokio::time::Instant;
use uuid::Uuid;

enum Hidden {
    Fighting,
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
            let (id, hidden) = match claim {
                EnemyClaim::Fighting { encounter, loot } => {
                    let reservation = pending.get_mut(&encounter).ok_or(Error::Corrupt)?;
                    if reservation.loot.replace(loot).is_some() {
                        return Err(Error::Corrupt);
                    }
                    (loot.id, Hidden::Fighting)
                }
                EnemyClaim::Respawning { enemy, remaining } => {
                    (enemy, Hidden::Until(now + remaining))
                }
            };
            if spawns.0.insert(id, hidden).is_some() {
                return Err(Error::Corrupt);
            }
        }
        Ok(spawns)
    }

    pub fn available(&self, id: u16) -> bool {
        !self.0.contains_key(&id)
    }

    pub fn engage(&mut self, id: u16) {
        self.0.insert(id, Hidden::Fighting);
    }

    pub fn finish(&mut self, loot: Loot, result: Outcome, now: Instant) {
        match result {
            Outcome::Active => {}
            Outcome::Victory => {
                let until = now + Duration::from_secs(u64::from(loot.respawn_secs));
                self.0.insert(loot.id, Hidden::Until(until));
            }
            Outcome::Defeat | Outcome::Draw | Outcome::Aborted => {
                self.0.remove(&loot.id);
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
    fn a_recovered_duel_stays_hidden_until_the_victory_deadline() {
        let now = Instant::now();
        let encounter = Uuid::now_v7();
        let loot = Loot {
            respawn_secs: 120,
            ..Loot::standard(24)
        };
        let mut pending = BTreeMap::from([(
            encounter,
            Reservation {
                owners: vec!["a".repeat(64)],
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
        assert!(!spawns.available(24) && !spawns.available(7));
        let settled = now + Duration::from_mins(15);
        assert_eq!(spawns.respawn(settled), [7]);
        assert!(spawns.available(7) && !spawns.available(24));
        spawns.finish(loot, Outcome::Victory, settled);
        assert!(
            spawns
                .respawn(settled + Duration::from_secs(119))
                .is_empty()
        );
        assert_eq!(spawns.respawn(settled + Duration::from_secs(120)), [24]);
        assert!(spawns.available(24));
    }

    #[test]
    fn only_a_victory_delays_the_next_challenge() {
        let mut spawns = Spawns::default();
        let now = Instant::now();
        let loot = Loot::standard(7);
        for result in [Outcome::Defeat, Outcome::Draw, Outcome::Aborted] {
            spawns.engage(7);
            spawns.finish(loot, Outcome::Active, now);
            assert!(!spawns.available(7));
            spawns.finish(loot, result, now);
            assert!(spawns.available(7));
        }
    }
}
