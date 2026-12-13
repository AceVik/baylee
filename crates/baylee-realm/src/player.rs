//! Connection lifecycle, authority checks and durable player actions.
use std::time::Duration;

use baylee_realm_store::Error;
use baylee_world_protocol::{
    Character, Command, Event, Notice, Npc, RealmOut, WorkerDown, ZONE_LIMIT, Zone, near,
};
use tokio::time::Instant;
use tracing::warn;
use uuid::Uuid;

use crate::{
    assignment::Lease,
    progression,
    realm::{Identity, Player, Realm},
};

const SAVE_INTERVAL: Duration = Duration::from_secs(5);

#[derive(Debug, thiserror::Error)]
pub(super) enum Refusal {
    #[error("request declined")]
    Intent(Notice),
    #[error(transparent)]
    Storage(#[from] Error),
}

impl From<Notice> for Refusal {
    fn from(value: Notice) -> Self {
        Self::Intent(value)
    }
}

pub(super) type ResultOf<T> = Result<T, Refusal>;

impl Realm<'_> {
    fn full(&self, zone: Zone) -> bool {
        self.players.values().filter(|p| p.c.zone == zone).count() >= ZONE_LIMIT
    }

    pub async fn join(
        &mut self,
        session: Uuid,
        identity: Identity,
        now: Instant,
    ) -> Result<(), Error> {
        // Reconnecting replaces the old link. A late Leave for its ID cannot
        // close the replacement or roll back the saved position.
        let prior = self
            .players
            .iter()
            .find(|(_, p)| p.identity.owner == identity.owner)
            .map(|(&id, _)| id)
            .or_else(|| {
                self.editors
                    .iter()
                    .find(|(_, p)| p.owner == identity.owner)
                    .map(|(&id, _)| id)
            });
        if let Some(old) = prior {
            self.leave(old, now).await?;
            self.out.push(RealmOut::Disconnect { session: old });
        }
        let stored = self.db.load(&identity.owner).await;
        match stored {
            Ok(Some(c)) if !self.full(c.zone) => self.enter(session, identity, c, now),
            Ok(None) if self.editors.len() < ZONE_LIMIT && !self.full(Zone::Town) => {
                self.editors.insert(session, identity);
                self.send(session, Event::Create);
            }
            denied => {
                if let Err(failure) = denied {
                    warn!(error=%failure,"character unavailable");
                }
                self.out.push(RealmOut::Disconnect { session });
            }
        }
        Ok(())
    }

    fn enter(&mut self, session: Uuid, identity: Identity, mut c: Character, now: Instant) {
        let busy = self
            .pending
            .values()
            .any(|r| r.owners.contains(&identity.owner));
        let area = self.world.zone(c.zone);
        let dirty = !area.walkable(c.at);
        if dirty {
            c.at = area.spawn;
        }
        let zone = c.zone;
        self.players.insert(
            session,
            Player {
                identity,
                c,
                busy,
                dirty,
                checkpoint: now + SAVE_INTERVAL,
            },
        );
        if !busy {
            self.presence(session, true);
        }
        self.refresh_zone(zone);
    }

    pub async fn leave(&mut self, session: Uuid, now: Instant) -> Result<(), Error> {
        self.editors.remove(&session);
        if let Some(p) = self.players.get(&session) {
            if !p.busy {
                self.checkpoint(session, now).await?;
                self.presence(session, false);
            }
            self.groups.leave(session);
            self.players.remove(&session);
            self.refresh_all();
        }
        Ok(())
    }

    pub async fn checkpoint(&mut self, session: Uuid, now: Instant) -> Result<(), Error> {
        let p = &self.players[&session];
        if p.dirty && !p.busy {
            self.commit(session, p.c.clone(), now).await?;
        }
        Ok(())
    }

    async fn commit(&mut self, session: Uuid, mut c: Character, now: Instant) -> Result<(), Error> {
        let Some(p) = self.players.get_mut(&session) else {
            return Err(Error::Conflict);
        };
        c.revision = c.revision.checked_add(1).ok_or(Error::Invalid)?;
        self.db.save(&p.identity.owner, &c).await?;
        p.c = c;
        p.dirty = false;
        p.checkpoint = now + SAVE_INTERVAL;
        Ok(())
    }

    pub fn nearby(&self, c: &Character, npc: u16) -> Result<&Npc, Notice> {
        let (zone, n) = self.world.npc(npc).ok_or(Notice::Unavailable)?;
        let at = self.positions.get(&npc).copied().unwrap_or(n.at);
        if zone != c.zone || !near(c.at, at) {
            return Err(Notice::TooFar);
        }
        Ok(n)
    }

    pub async fn input(
        &mut self,
        session: Uuid,
        command: Command,
        now: Instant,
    ) -> Result<(), Error> {
        if !self.players.contains_key(&session) && !self.editors.contains_key(&session) {
            return Ok(());
        }
        match self.act(session, command, now).await {
            Ok(()) => {}
            Err(Refusal::Intent(reason)) => self.notify(session, reason),
            // Unknown commits require re-reading both the reservation and
            // character tables. Drop the link rather than guessing a result.
            Err(Refusal::Storage(error)) => return Err(error),
        }
        Ok(())
    }

    async fn travel(&mut self, session: Uuid, now: Instant) -> ResultOf<()> {
        let current = &self.players[&session].c;
        if !near(current.at, self.world.zone(current.zone).exit) {
            return Err(Notice::TooFar.into());
        }
        let dest = match current.zone {
            Zone::Town => Zone::Forest,
            Zone::Forest => Zone::Town,
        };
        if self.assignments.get(dest).is_none() || self.full(dest) {
            return Err(Notice::Unavailable.into());
        }
        let mut next = current.clone();
        next.zone = dest;
        next.at = self.world.zone(dest).spawn;
        self.presence(session, false);
        self.commit(session, next, now).await?;
        self.presence(session, true);
        self.groups.cancel(session);
        self.refresh_all();
        Ok(())
    }

    async fn act(&mut self, session: Uuid, command: Command, now: Instant) -> ResultOf<()> {
        if let Command::Create {
            appearance,
            starter,
        } = command
        {
            let identity = self.editors.get(&session).ok_or(Notice::Unavailable)?;
            if self.full(Zone::Town) {
                return Err(Notice::Unavailable.into());
            }
            let c = progression::create(appearance, starter, self.world.zone(Zone::Town).spawn)?;
            self.db.save(&identity.owner, &c).await?;
            let identity = self.editors.remove(&session).ok_or(Notice::Unavailable)?;
            self.enter(session, identity, c, now);
            return Ok(());
        }
        let p = self.players.get(&session).ok_or(Notice::Unavailable)?;
        if p.busy {
            return Err(Notice::Busy.into());
        }
        let zone = p.c.zone;
        let Lease { worker, epoch } = self.assignments.get(zone).ok_or(Notice::Interrupted)?;
        let area = self.world.zone(zone);
        match command {
            Command::Move(to) => {
                if !area.walkable(to) {
                    return Err(Notice::Unavailable.into());
                }
                self.out.push(RealmOut::Worker {
                    worker,
                    message: WorkerDown::Move {
                        zone,
                        epoch,
                        id: p.c.id,
                        to,
                    },
                });
            }
            Command::Talk(id) => {
                self.nearby(&p.c, id)?;
                self.send(session, Event::Dialogue(id));
            }
            Command::Travel => self.travel(session, now).await?,
            Command::Invite(id) | Command::Answer { leader: id, .. } => {
                let other = self.session_for(id).ok_or(Notice::Party)?;
                let peer = &self.players[&other];
                if peer.busy || peer.c.zone != zone {
                    return Err(Notice::Party.into());
                }
                if let Command::Answer { accept, .. } = command {
                    self.groups.answer(session, other, accept, now)?;
                    self.refresh_all();
                } else {
                    self.groups.invite(session, other, now)?;
                    self.refresh(other);
                    self.send(session, Event::Notice(Notice::Invited));
                }
            }
            Command::LeaveParty => {
                if self.groups.roster(session).is_empty() {
                    return Err(Notice::Party.into());
                }
                self.groups.leave(session);
                self.refresh_all();
            }
            Command::Challenge(enemy) => self.challenge(session, enemy, now).await?,
            Command::Barter {
                with,
                give,
                receive,
            } => self.offer(session, with, give, receive, now)?,
            Command::Respond { offer, accept } => self.respond(session, offer, accept, now).await?,
            Command::Ready { check, accept } => {
                let launch = self.groups.vote(session, check, accept, now)?;
                self.refresh_all();
                if let Some((leader, enemy)) = launch {
                    self.launch(leader, enemy, now).await?;
                }
            }
            _ => {
                let (next, notice) = self.edit(&p.c, &command)?;
                if next != p.c {
                    self.commit(session, next, now).await?;
                }
                self.refresh(session);
                if let Some(msg) = notice {
                    self.notify(session, msg);
                }
            }
        }
        Ok(())
    }

    fn edit(
        &self,
        c: &Character,
        command: &Command,
    ) -> Result<(Character, Option<Notice>), Notice> {
        let mut next = c.clone();
        let mut notice = None;
        match *command {
            Command::Accept(id) | Command::Complete(id) => {
                let q = progression::quest(self.world, c)
                    .filter(|q| q.id == id)
                    .ok_or(Notice::Objective)?;
                if matches!(command, Command::Accept(_)) {
                    self.nearby(c, q.from)?;
                    progression::accept(&mut next, q)?;
                } else {
                    self.nearby(c, q.to)?;
                    progression::complete(&mut next, q)?;
                    notice = Some(Notice::Completed);
                }
            }
            Command::Buy { npc, item } => {
                progression::purchase(&mut next, self.nearby(c, npc)?, item)?;
                notice = Some(Notice::Purchased);
            }
            Command::Equip { item, equipped } => progression::equip(&mut next, item, equipped)?,
            _ => return Err(Notice::Unavailable),
        }
        Ok((next, notice))
    }
}
