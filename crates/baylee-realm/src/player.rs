//! Connection lifecycle, authority checks and durable player actions.
mod memory;
mod roster;
pub(super) use roster::Editor;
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
        !self.world.regions().contains(&zone)
            || self.players.values().filter(|p| p.c.zone == zone).count() >= ZONE_LIMIT
    }

    pub async fn join(
        &mut self,
        session: Uuid,
        identity: Identity,
        now: Instant,
    ) -> Result<(), Error> {
        // A link has exactly one identity for its lifetime.
        if self.players.contains_key(&session) || self.editors.contains_key(&session) {
            return Ok(());
        }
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
                    .find(|(_, p)| p.identity.owner == identity.owner)
                    .map(|(&id, _)| id)
            });
        if let Some(old) = prior {
            self.leave(old, now).await?;
            self.out.push(RealmOut::Disconnect { session: old });
        }
        if let Err(failure) = self.choose_hero(session, identity, now).await {
            warn!(error=%failure,"character selection unavailable");
            self.out.push(RealmOut::Disconnect { session });
        }
        Ok(())
    }

    fn enter(&mut self, session: Uuid, identity: Identity, mut c: Character, now: Instant) {
        let busy = self
            .pending
            .values()
            .any(|r| r.owners.contains(&identity.owner));
        let area = self.world.zone(c.zone);
        let mut dirty = !area.walkable(c.at);
        if dirty {
            c.at = area.spawn;
        }
        if !busy {
            dirty |= self.stories.restore(self.world, &mut c);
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

    pub(super) async fn commit(
        &mut self,
        session: Uuid,
        mut c: Character,
        now: Instant,
    ) -> Result<(), Error> {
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
        if zone != c.zone || !near(c.at, at) || !self.world.zone(zone).traversable(c.at, at) {
            return Err(Notice::TooFar);
        }
        if !self.available(npc) {
            return Err(Notice::Busy);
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

    // Both a nearby interaction and crossing a trail on foot arrive here.
    // The destination is derived locally from the accepted position.
    pub(super) async fn travel(&mut self, session: Uuid, dest: Zone, now: Instant) -> ResultOf<()> {
        let current = &self.players[&session].c;
        if !self
            .assignments
            .get(dest)
            .is_some_and(|lease| self.assignments.owns(dest, lease, now))
            || self.full(dest)
        {
            return Err(Notice::Unavailable.into());
        }
        let mut next = current.clone();
        next.zone = dest;
        next.at = self
            .world
            .landing(current.zone, dest)
            .ok_or(Notice::Unavailable)?;
        self.presence(session, false);
        self.commit(session, next, now).await?;
        self.presence(session, true);
        self.groups.cancel(session);
        self.refresh_all();
        Ok(())
    }

    async fn talk(&mut self, session: Uuid, id: u16, now: Instant) -> ResultOf<()> {
        let p = self.players.get(&session).ok_or(Notice::Unavailable)?;
        self.nearby(&p.c, id)?;
        if p.c.met.contains(&id) {
            let name = p.identity.character_name(&p.c);
            let reply = memory::greet(self.world, &p.c, name, id);
            self.send(session, reply);
        } else {
            let mut hero = p.c.clone();
            // Bound old IDs after a content pack change without retaining conversations.
            hero.met
                .retain(|speaker| self.world.npc(*speaker).is_some());
            hero.met.push(id);
            self.commit(session, hero, now).await?;
            self.refresh(session);
            self.send(session, Event::Dialogue(id));
        }
        Ok(())
    }

    fn leave_party(&mut self, session: Uuid) -> ResultOf<()> {
        if self.groups.roster(session).is_empty() {
            return Err(Notice::Party.into());
        }
        self.groups.leave(session);
        self.refresh_all();
        Ok(())
    }

    async fn act(&mut self, session: Uuid, command: Command, now: Instant) -> ResultOf<()> {
        if self.editors.contains_key(&session) {
            return self.select_hero(session, command, now).await;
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
                let to = area.approach(p.c.at, to).ok_or(Notice::Unavailable)?;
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
            Command::Steer(direction) => {
                if !direction.valid_steering() {
                    return Err(Notice::Unavailable.into());
                }
                self.out.push(RealmOut::Worker {
                    worker,
                    message: WorkerDown::Steer {
                        zone,
                        epoch,
                        id: p.c.id,
                        direction,
                    },
                });
            }
            Command::Talk(id) => self.talk(session, id, now).await?,
            Command::Travel => {
                let dest = area.gate(p.c.at).ok_or(Notice::TooFar)?;
                self.travel(session, dest, now).await?;
            }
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
            Command::LeaveParty => self.leave_party(session)?,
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
            Command::UseDeck(_) | Command::SaveDeck { .. }
                if self.groups.proposed(session).is_some() =>
            {
                return Err(Notice::Busy.into());
            }
            _ => {
                let (next, notice) = self.edit(&p.c, &command)?;
                let changed_outfit = next.equipped != p.c.equipped;
                if next != p.c {
                    self.commit(session, next, now).await?;
                }
                if changed_outfit {
                    self.refresh_zone(zone);
                } else {
                    self.refresh(session);
                }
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
                    crate::story::finish_campaign(self.world, &mut next);
                    notice = Some(Notice::Completed);
                }
            }
            Command::Buy { npc, item } => {
                progression::purchase(&mut next, self.nearby(c, npc)?, item)?;
                notice = Some(Notice::Purchased);
            }
            Command::Equip { item, equipped } => progression::equip(&mut next, item, equipped)?,
            Command::UseDeck(slot) => select_deck(&mut next, slot, None)?,
            Command::SaveDeck { slot, ref counts } => select_deck(&mut next, slot, Some(counts))?,
            _ => return Err(Notice::Unavailable),
        }
        Ok((next, notice))
    }
}

/// Check the requested list against this character's own unlocks before
/// switching. The ordinary character commit persists both choices together.
fn select_deck(c: &mut Character, slot: u8, replacement: Option<&[u8]>) -> Result<(), Notice> {
    let deck = c
        .decks
        .get_mut(usize::from(slot))
        .ok_or(Notice::Unavailable)?;
    if let Some(counts) = replacement {
        if !baylee_world_protocol::decks::valid_counts(counts, c.earned, c.victories) {
            return Err(Notice::Unavailable);
        }
        counts.clone_into(deck);
    }
    c.starter = slot;
    Ok(())
}

#[test]
fn invalid_saves_are_atomic_and_switching_preserves_the_other_lists() {
    use baylee_world_protocol::{Appearance, Point, decks};
    let mut c = progression::create(Appearance::default(), 0, Point::default()).unwrap();
    let original = c.clone();
    let locked = decks::starter(1, true).unwrap();
    assert!(select_deck(&mut c, 2, Some(&locked)).is_err());
    assert!(select_deck(&mut c, 3, None).is_err());
    assert_eq!(c, original);
    let list = decks::starter(1, false).unwrap();
    select_deck(&mut c, 2, Some(&list)).unwrap();
    assert_eq!(c.starter, 2);
    select_deck(&mut c, 0, None).unwrap();
    assert_eq!(c.decks[2], list);
    select_deck(&mut c, 2, Some(&[])).unwrap();
    assert!(decks::stock(&c.decks));
}
