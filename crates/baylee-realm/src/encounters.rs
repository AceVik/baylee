//! Reservation precedes handoff. Independent of zone availability, a confirmed
//! gateway outcome can settle while every member is offline.
use crate::{
    player::ResultOf,
    progression,
    realm::{Realm, Reservation},
};
use baylee_realm_store::Error;
use baylee_world_protocol::{Entrant, Notice, NpcRole, Outcome, RealmOut, rpg};
use std::time::Duration;
use tokio::time::Instant;
use tracing::info;
use uuid::Uuid;

mod practice;
mod spawns;
pub(super) use practice::Invitations;
pub(super) use spawns::Spawns;

struct Frozen {
    snapshots: Vec<(String, baylee_world_protocol::Character)>,
    players: Vec<Entrant>,
}

/// Keep both sets of facts aligned with the durable launch order, even when
/// the players have disconnected. A partial set must never grant a payout.
fn recorded_seats(
    party: usize,
    final_life: &[i32],
    eliminated: &[bool],
) -> Result<impl Iterator<Item = (Option<i32>, bool)>, Error> {
    // COMPAT(world v9): archived outcomes carry no seat life at all.
    if (!final_life.is_empty() && final_life.len() != party)
        || (!eliminated.is_empty() && eliminated.len() != final_life.len())
    {
        return Err(Error::Invalid);
    }
    // COMPAT(world v10): no elimination evidence means no penalty.
    // A zero or negative life total alone does not establish a loss.
    Ok((0..party).map(move |seat| {
        (
            final_life.get(seat).copied(),
            eliminated.get(seat).copied().unwrap_or(false),
        )
    }))
}

#[test]
fn seat_evidence_is_ordered_complete_and_independent_of_life() {
    let seats =
        |life: &[i32], out: &[bool]| recorded_seats(2, life, out).map(Iterator::collect::<Vec<_>>);
    assert_eq!(
        seats(&[0, 7], &[false, true]),
        Ok(vec![(Some(0), false), (Some(7), true)])
    );
    assert_eq!(
        seats(&[5, 0], &[]),
        Ok(vec![(Some(5), false), (Some(0), false)])
    );
    assert_eq!(seats(&[], &[]), Ok(vec![(None, false), (None, false)]));
    assert_eq!(seats(&[5], &[false]), Err(Error::Invalid));
    assert_eq!(seats(&[5, 4], &[true]), Err(Error::Invalid));
    assert_eq!(seats(&[], &[false, false]), Err(Error::Invalid));
}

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
        let participants = self.eligible(host, enemy)?;
        if participants.len() == 1 {
            return self.reserve(participants, enemy, now).await;
        }
        self.groups.propose(host, enemy, now)?;
        for session in participants {
            self.stories.interrupt_dialogue(session);
            self.stop_walk(session);
        }
        self.refresh_all();
        Ok(())
    }

    pub async fn launch(&mut self, host: Uuid, enemy: u16, now: Instant) -> ResultOf<()> {
        let team = self.eligible(host, enemy)?;
        self.reserve(team, enemy, now).await
    }

    /// Gathered parties keep their normal ready check. A straggler who
    /// attracts attention alone fights alone, without summoning distant allies.
    pub(super) async fn ambush(&mut self, session: Uuid, enemy: u16, now: Instant) -> ResultOf<()> {
        let p = self.players.get(&session).ok_or(Notice::Unavailable)?;
        if p.busy || self.groups.proposed(session).is_some() {
            return Err(Notice::Busy.into());
        }
        let npc = self.nearby(&p.c, enemy)?;
        if npc.disposition != baylee_world_protocol::Disposition::Aggressive {
            return Err(Notice::Unavailable.into());
        }
        if let Some(&leader) = self.groups.roster(session).first()
            && self.eligible(leader, enemy).is_ok()
        {
            return self.challenge(leader, enemy, now).await;
        }
        self.reserve(vec![session], enemy, now).await
    }

    async fn reserve(&mut self, team: Vec<Uuid>, enemy: u16, now: Instant) -> ResultOf<()> {
        let (zone, npc) = self.world.npc(enemy).ok_or(Notice::Unavailable)?;
        let rival = baylee_world_protocol::Rival {
            zone,
            name: npc.name.clone(),
        };
        let mut loot = self.world.loot(enemy).ok_or(Notice::Unavailable)?;
        // Patrols continue during a duel. Freeze the actual contact point and
        // house deck tier with the payout, including on coordinator recovery.
        let tier = self.world.tier(enemy);
        loot.site = Some(self.positions.get(&enemy).copied().unwrap_or(npc.at));
        loot.tier = Some(tier);
        loot.level.get_or_insert_with(|| rpg::enemy_level(tier));
        let Frozen { snapshots, players } = self.freeze(&team, now).await?;
        let encounter = Uuid::now_v7();
        self.db
            .reserve_enemy_at(encounter, &snapshots, loot)
            .await?;
        self.spawns.engage(enemy);
        self.groups.cancel_challenges(enemy);
        info!(%encounter, seats=team.len(),enemy,"reserved adventure encounter");
        self.depart(encounter, &team, snapshots, Some(loot), now);
        self.out.push(RealmOut::Launch {
            encounter,
            rival,
            players,
            tier,
            enemy: loot.enemy_setup(),
        });
        self.refresh_all();
        Ok(())
    }

    async fn freeze(&mut self, team: &[Uuid], now: Instant) -> ResultOf<Frozen> {
        let mut snapshots = Vec::new();
        let mut players = Vec::new();
        for &session in team {
            self.checkpoint(session, now).await?;
            let p = &self.players[&session];
            snapshots.push((p.identity.owner.clone(), p.c.clone()));
            players.push(Entrant {
                expedition: Some(baylee_world_protocol::decks::expedition::Permit::for_hero(
                    &p.c,
                )),
                session,
                starter: p.c.starter,
                life: p.c.current_life(),
                opening: p.c.rpg.talents.opening(p.c.starter),
                earned: p.c.earned,
                victories: p.c.victories,
                cards: p.c.cards.clone(),
                deck: p.c.decks[usize::from(p.c.starter)].clone(),
            });
        }
        Ok(Frozen { snapshots, players })
    }

    fn depart(
        &mut self,
        encounter: Uuid,
        team: &[Uuid],
        snapshots: Vec<(String, baylee_world_protocol::Character)>,
        loot: Option<baylee_world_engine::Loot>,
        now: Instant,
    ) {
        self.pending.insert(
            encounter,
            Reservation {
                loot,
                owners: snapshots.into_iter().map(|(owner, _)| owner).collect(),
                check_at: now + Duration::from_secs(12),
            },
        );
        for &session in team {
            self.stories.interrupt_dialogue(session);
            self.behaviour.forget(session);
            self.groups.cancel(session);
            self.presence(session, false);
            if let Some(p) = self.players.get_mut(&session) {
                p.busy = true;
            }
        }
    }

    pub async fn settle(
        &mut self,
        encounter: Uuid,
        result: Outcome,
        final_life: &[i32],
        eliminated: &[bool],
        now: Instant,
    ) -> Result<(), Error> {
        let Some(res) = self.pending.get(&encounter) else {
            return Ok(());
        };
        if result == Outcome::Active {
            return Ok(());
        }
        // Historical encounters also had no loot. Only an explicit durable
        // duel reservation may bypass the PvE settlement path on recovery.
        let duel = res.loot.is_none() && self.db.is_duel(encounter).await?;
        let (life, lost) = if duel {
            if res.owners.len() != 2 {
                return Err(Error::Corrupt);
            }
            // The gateway confirms one winning side. Its life evidence
            // describes seat zero only and never modifies either hero.
            (&[][..], &[][..])
        } else {
            (final_life, eliminated)
        };
        let seats = recorded_seats(res.owners.len(), life, lost)?;
        let mut updates = Vec::with_capacity(res.owners.len());
        let mut messages = Vec::with_capacity(res.owners.len());
        for (seat, (owner, (end, lost))) in res.owners.iter().zip(seats).enumerate() {
            let mut c = self
                .db
                .reserved(owner, encounter)
                .await?
                .ok_or(Error::Corrupt)?;
            messages.push(if duel {
                practice::result(result, seat == 0)
            } else {
                progression::settle(self.world, &mut c, result, res.loot, encounter, end, lost)
            });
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
                p.dirty |= progression::drops::restore(self.world, &mut c);
                p.dirty |= super::player::convert_decks(&mut c);
                p.dirty |= progression::portal::restore(self.world, &mut c);
                p.dirty |= self.stories.restore(self.world, &mut c);
                p.c = c;
                self.behaviour.recover(id, now);
                self.presence(id, true);
                self.notify(id, notice);
            }
        }
        self.refresh_all();
        Ok(())
    }
}
