//! Reservation precedes handoff. Independent of zone availability, a confirmed
//! gateway outcome can settle while every member is offline.
use crate::{
    player::ResultOf,
    progression,
    realm::{Realm, Reservation},
};
use baylee_realm_store::Error;
use baylee_world_protocol::{Entrant, Notice, NpcRole, Outcome, RealmOut};
use std::time::Duration;
use tokio::time::Instant;
use tracing::info;
use uuid::Uuid;

mod spawns;
pub(super) use spawns::Spawns;

impl Realm<'_> {
    pub fn available(&self, npc: u16) -> bool {
        self.spawns.available(npc)
    }

    fn eligible(&self, host: Uuid, enemy: u16) -> Result<Vec<Uuid>, Notice> {
        let party = self.groups.roster(host);
        if party.first().is_some_and(|id| *id != host) {
            return Err(Notice::Party);
        }
        let participants = if party.is_empty() {
            vec![host]
        } else {
            party.to_vec()
        };
        for id in &participants {
            let p = self.players.get(id).ok_or(Notice::Party)?;
            if p.busy {
                return Err(Notice::Busy);
            }
            let npc = self.nearby(&p.c, enemy)?;
            if npc.role != NpcRole::Enemy {
                return Err(Notice::Unavailable);
            }
        }
        Ok(participants)
    }

    pub async fn challenge(&mut self, host: Uuid, enemy: u16, now: Instant) -> ResultOf<()> {
        if self.eligible(host, enemy)?.len() == 1 {
            return self.launch(host, enemy, now).await;
        }
        self.groups.propose(host, enemy, now)?;
        self.refresh_all();
        Ok(())
    }

    pub async fn launch(&mut self, host: Uuid, enemy: u16, now: Instant) -> ResultOf<()> {
        let team = self.eligible(host, enemy)?;
        let loot = self.world.loot(enemy).ok_or(Notice::Unavailable)?;
        let mut snapshots = Vec::new();
        let mut players = Vec::new();
        for &session in &team {
            self.checkpoint(session, now).await?;
            let p = &self.players[&session];
            snapshots.push((p.identity.owner.clone(), p.c.clone()));
            players.push(Entrant {
                session,
                starter: p.c.starter,
                bonus_life: baylee_world_protocol::bonus_life(&p.c),
                earned: p.c.earned,
                victories: p.c.victories,
                deck: p.c.decks[usize::from(p.c.starter)].clone(),
            });
        }
        let encounter = Uuid::now_v7();
        self.db
            .reserve_enemy_at(encounter, &snapshots, loot)
            .await?;
        self.spawns.engage(enemy);
        self.groups.cancel_challenges(enemy);
        info!(%encounter, seats=team.len(),enemy,"reserved adventure encounter");
        self.pending.insert(
            encounter,
            Reservation {
                loot: Some(loot),
                owners: snapshots.into_iter().map(|(owner, _)| owner).collect(),
                check_at: now + Duration::from_secs(12),
            },
        );
        for session in team {
            self.groups.cancel(session);
            self.presence(session, false);
            if let Some(p) = self.players.get_mut(&session) {
                p.busy = true;
            }
        }
        self.out.push(RealmOut::Launch {
            encounter,
            players,
            tier: self.world.tier(enemy),
        });
        self.refresh_all();
        Ok(())
    }

    pub async fn settle(
        &mut self,
        encounter: Uuid,
        result: Outcome,
        now: Instant,
    ) -> Result<(), Error> {
        let Some(res) = self.pending.get(&encounter) else {
            return Ok(());
        };
        if result == Outcome::Active {
            return Ok(());
        }
        let mut updates = Vec::with_capacity(res.owners.len());
        let mut messages = Vec::with_capacity(res.owners.len());
        for owner in &res.owners {
            let mut c = self
                .db
                .reserved(owner, encounter)
                .await?
                .ok_or(Error::Corrupt)?;
            messages.push(progression::reward(self.world, &mut c, result, res.loot));
            c.revision = c.revision.checked_add(1).ok_or(Error::Invalid)?;
            updates.push((owner.clone(), c));
        }
        self.db.settle(encounter, result, &updates).await?;
        if let Some(loot) = res.loot {
            // The database starts the cooldown at settlement, which can be
            // appreciably later than receipt of the gateway's result.
            self.spawns.finish(loot, result, Instant::now());
        }
        self.pending.remove(&encounter);
        info!(%encounter,?result,"adventure settlement committed");
        for ((owner, mut c), notice) in updates.into_iter().zip(messages) {
            if let Some((&id, p)) = self
                .players
                .iter_mut()
                .find(|(_, p)| p.identity.owner == owner && p.c.id == c.id)
            {
                p.busy = false;
                p.checkpoint = now + Duration::from_secs(5);
                let area = self.world.zone(c.zone);
                p.dirty = !area.walkable(c.at);
                if p.dirty {
                    c.at = area.spawn;
                }
                p.dirty |= self.stories.restore(self.world, &mut c);
                p.c = c;
                self.presence(id, true);
                self.notify(id, notice);
            }
        }
        self.refresh_all();
        Ok(())
    }
}
