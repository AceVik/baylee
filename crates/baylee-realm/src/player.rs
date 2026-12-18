//! Connection lifecycle, authority checks and durable player actions.
mod follow;
mod loadout;
pub(super) use follow::Follow;
mod market;
pub(super) use loadout::convert_decks;
use loadout::{expand_deck, select_deck};
pub(crate) mod memory;
mod rally;
pub(super) use rally::Rallies;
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

    async fn enter(
        &mut self,
        session: Uuid,
        identity: Identity,
        mut c: Character,
        now: Instant,
    ) -> Result<(), Error> {
        let friends = self.db.friends(&identity.owner, c.id).await?;
        if let Some(guild) = self.db.guild(&identity.owner, c.id).await? {
            self.guilds.install(guild);
        }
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
            dirty |= convert_decks(&mut c);
            dirty |= progression::drops::restore(self.world, &mut c);
            dirty |= progression::portal::restore(self.world, &mut c);
            dirty |= self.stories.restore(self.world, &mut c);
        }
        let zone = c.zone;
        self.friends.enter(session, c.id, friends);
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
            self.enter_zone(session);
        }
        self.refresh_zone(zone);
        Ok(())
    }

    pub async fn leave(&mut self, session: Uuid, now: Instant) -> Result<(), Error> {
        self.stories.forget_session(session);
        self.behaviour.forget(session);
        self.editors.remove(&session);
        if let Some(p) = self.players.get(&session) {
            if !p.busy {
                let zone = p.c.zone;
                self.checkpoint(session, now).await?;
                self.leave_zone(session, zone);
            }
            self.groups.leave(session);
            if let Some(player) = self.players.remove(&session) {
                self.friends.leave(session, player.c.id);
                self.guilds.disconnect(session, player.c.id, &self.players);
            }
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
        let changed_speed = !p.busy
            && p.c.zone == c.zone
            && p.c.effects().speed_percent != c.effects().speed_percent;
        p.c = c;
        p.dirty = false;
        p.checkpoint = now + SAVE_INTERVAL;
        if changed_speed {
            self.sync_walk_speed(session);
        }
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
        let reconsider = match command {
            Command::EndDialogue(id) => self.stories.talking(session, id),
            Command::Talk(_) | Command::Challenge(_) | Command::Ready { .. } => true,
            _ => false,
        };
        match self.act(session, command, now).await {
            Ok(()) => {
                if reconsider && let Some(p) = self.players.get(&session) {
                    self.react(p.c.zone, now).await?;
                }
            }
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
        let next = progression::portal::trail(self.world, &self.players[&session].c, dest)?;
        self.transfer(session, next, now).await
    }

    // Roads, rallies and both kinds of portal share the same admission.
    // Save position, discovery and the one-use return in a single revision
    // before notifying either worker or cancelling session interactions.
    async fn transfer(&mut self, session: Uuid, next: Character, now: Instant) -> ResultOf<()> {
        let player = &self.players[&session];
        if player.busy || self.groups.proposed(session).is_some() {
            return Err(Notice::Busy.into());
        }
        let from = player.c.zone;
        let dest = next.zone;
        if from == dest
            || !self.assignments.can_transfer(from, dest, now)
            || self.full(dest)
            || !self.world.zone(dest).walkable(next.at)
        {
            return Err(Notice::Unavailable.into());
        }
        self.commit(session, next, now).await?;
        self.leave_zone(session, from);
        self.behaviour.forget(session);
        self.stories.interrupt_dialogue(session);
        self.enter_zone(session);
        self.groups.cancel(session);
        self.refresh_all();
        Ok(())
    }

    async fn talk(&mut self, session: Uuid, id: u16, now: Instant) -> ResultOf<()> {
        if self.groups.proposed(session).is_some() {
            return Err(Notice::Busy.into());
        }
        let p = self.players.get(&session).ok_or(Notice::Unavailable)?;
        if self.nearby(&p.c, id)?.role == baylee_world_protocol::NpcRole::Enemy {
            return Err(Notice::Unavailable.into());
        }
        let meeting = if p.c.met.contains(&id) {
            memory::Meeting::Return
        } else {
            let mut hero = p.c.clone();
            // Bound old IDs after a content pack change without retaining conversations.
            hero.met
                .retain(|speaker| self.world.npc(*speaker).is_some());
            hero.met.push(id);
            self.commit(session, hero, now).await?;
            self.refresh(session);
            memory::Meeting::First
        };
        self.converse(session, id, meeting, now);
        self.stop_walk(session);
        Ok(())
    }

    fn converse(&mut self, session: Uuid, id: u16, meeting: memory::Meeting, now: Instant) {
        let hero = &self.players[&session].c;
        let reply = self
            .stories
            .greet(self.world, hero, session, id, meeting, now);
        self.send(session, reply);
    }

    fn leave_party(&mut self, session: Uuid) -> ResultOf<()> {
        if self.groups.roster(session).is_empty() {
            return Err(Notice::Party.into());
        }
        self.groups.leave(session);
        self.refresh_all();
        Ok(())
    }

    // A separated party member can be at a table on their own. Never
    // merge a roster while any of its characters is reserved for battle.
    fn party_peer(&self, session: Uuid, avatar: Uuid) -> Result<Uuid, Notice> {
        let other = self.session_for(avatar).ok_or(Notice::Party)?;
        for id in [session, other] {
            let roster = self.groups.roster(id);
            let seats = if roster.is_empty() {
                std::slice::from_ref(&id)
            } else {
                roster
            };
            if seats
                .iter()
                .any(|seat| self.players.get(seat).is_none_or(|p| p.busy))
            {
                return Err(Notice::Party);
            }
        }
        Ok(other)
    }

    fn invite_party(&mut self, session: Uuid, avatar: Uuid, now: Instant) -> ResultOf<()> {
        let target = self.party_peer(session, avatar)?;
        // The targeted actor shares this zone. Their leader can answer
        // remotely. A transfer on either side cancels the invitation.
        if self.players[&target].c.zone != self.players[&session].c.zone {
            return Err(Notice::Party.into());
        }
        let recipient = self.groups.invite(session, target, now)?;
        self.refresh(recipient);
        self.send(session, Event::Notice(Notice::Invited));
        Ok(())
    }

    fn manual_walk(&mut self, session: Uuid, lease: Lease, command: &Command) -> ResultOf<()> {
        let c = &self.players[&session].c;
        let Lease { worker, epoch } = lease;
        let zone = c.zone;
        let message = match *command {
            Command::Move(to) => WorkerDown::Move {
                zone,
                epoch,
                id: c.id,
                to: self
                    .world
                    .zone(zone)
                    .approach(c.at, to)
                    .ok_or(Notice::Unavailable)?,
            },
            Command::Steer(direction) if direction.valid_steering() => WorkerDown::Steer {
                zone,
                epoch,
                id: c.id,
                direction,
            },
            _ => return Err(Notice::Unavailable.into()),
        };
        self.follows.remove(&session);
        self.out.push(RealmOut::Worker { worker, message });
        Ok(())
    }

    async fn answer_check(
        &mut self,
        session: Uuid,
        check: Uuid,
        accept: bool,
        now: Instant,
    ) -> ResultOf<()> {
        if accept {
            let host = self.groups.inviter(session, check, now)?;
            self.joinable(host, session)?;
        }
        let launch = self.groups.vote(session, check, accept, now)?;
        if accept {
            self.stop_walk(session);
        }
        self.refresh_all();
        if let Some(host) = launch {
            self.launch(host, now).await?;
        }
        Ok(())
    }

    async fn act(&mut self, session: Uuid, command: Command, now: Instant) -> ResultOf<()> {
        if let Command::EndDialogue(id) = command {
            self.stories.end_dialogue(session, id);
            return Ok(());
        }
        if self.editors.contains_key(&session) {
            return self.select_hero(session, command, now).await;
        }
        let p = self.players.get(&session).ok_or(Notice::Unavailable)?;
        let joined = self.groups.proposed(session).is_some();
        // A late key release can cross the automatic stop or reservation.
        if (p.busy || joined)
            && matches!(command, Command::Steer(direction) if direction == baylee_world_protocol::Point::default())
        {
            return Ok(());
        }
        if p.busy
            || (joined
                && matches!(
                    command,
                    Command::Move(_)
                        | Command::Steer(_)
                        | Command::Travel
                        | Command::Waypoint(_)
                        | Command::TownPortal
                        | Command::LeaveParty
                ))
        {
            return Err(Notice::Busy.into());
        }
        let zone = p.c.zone;
        let lease = self.assignments.get(zone).ok_or(Notice::Interrupted)?;
        let area = self.world.zone(zone);
        match command {
            Command::Guild(request) => self.guild_command(session, request, now).await?,
            Command::Friend { player, add } => self.edit_friend(session, player, add).await?,
            Command::ChallengePlayer(target) => self.challenge_player(session, target, now)?,
            Command::AnswerDuel {
                challenger,
                invitation,
                accept,
            } => {
                self.answer_duel(session, challenger, invitation, accept, now)
                    .await?;
            }
            Command::Market(action) => self.market_command(session, action, now).await?,
            Command::Follow(id) => self.follow(session, id, now)?,
            Command::Watch(id) => self.watch(session, id)?,
            Command::Rally(id) => self.rally(session, id, now).await?,
            Command::Move(_) | Command::Steer(_) => self.manual_walk(session, lease, &command)?,
            Command::Talk(id) => self.talk(session, id, now).await?,
            Command::Travel => {
                let dest = area.gate(p.c.at).ok_or(Notice::TooFar)?;
                self.travel(session, dest, now).await?;
            }
            Command::Waypoint(dest) => {
                let next = progression::portal::waypoint(self.world, &p.c, dest)?;
                self.transfer(session, next, now).await?;
            }
            Command::TownPortal => {
                let next = progression::portal::use_portal(self.world, &p.c)?;
                self.transfer(session, next, now).await?;
            }
            Command::Invite(id) => self.invite_party(session, id, now)?,
            Command::Answer {
                leader,
                invitation,
                accept,
            } => {
                let sender = self.party_peer(session, leader)?;
                self.groups
                    .answer(session, sender, invitation, accept, now)?;
                self.refresh_all();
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
                self.answer_check(session, check, accept, now).await?;
            }
            Command::UseDeck(_)
            | Command::ExpandDeck { .. }
            | Command::SaveDeck { .. }
            | Command::Progress { .. }
            | Command::Consume { .. }
                if joined =>
            {
                return Err(Notice::Busy.into());
            }
            _ => self.apply_edit(session, &command, now).await?,
        }
        Ok(())
    }

    async fn apply_edit(&mut self, session: Uuid, command: &Command, now: Instant) -> ResultOf<()> {
        let current = &self.players[&session].c;
        let (next, notice) = self.edit(current, command)?;
        let handover = if matches!(command, Command::Complete(_)) {
            progression::quest(self.world, current).map(|q| q.to)
        } else {
            None
        };
        let zone = current.zone;
        let changed_outfit = next.equipped != current.equipped;
        if next != *current {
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
        if let Some(id) = handover
            && self.stories.talking(session, id)
        {
            self.converse(session, id, memory::Meeting::Handover, now);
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
            Command::Progress { slot, change } => {
                progression::progress(&mut next, slot, change)?;
            }
            Command::Pickup(id) => {
                progression::drops::pickup(self.world, &mut next, id)?;
                notice = Some(Notice::PickedUp);
            }
            Command::Consume { slot, item } => {
                progression::consume(&mut next, slot, item)?;
            }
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
            Command::Sell {
                npc,
                slot,
                count,
                item,
            } => {
                progression::commerce::sell(&mut next, self.nearby(c, npc)?, slot, item, count)?;
                notice = Some(Notice::Sold);
            }
            Command::SellCard { npc, index } => {
                progression::commerce::sell_card(&mut next, self.nearby(c, npc)?, index)?;
                notice = Some(Notice::Sold);
            }
            Command::MoveItem {
                from,
                to,
                count,
                item,
            } => {
                if !next.move_item(from, to, count, item) {
                    return Err(Notice::Unavailable);
                }
            }
            Command::UnequipTo { item, slot } => {
                if !next.set_worn(item, false, Some(slot)) {
                    return Err(Notice::Unavailable);
                }
            }
            Command::Equip { item, equipped } => progression::equip(&mut next, item, equipped)?,
            Command::UseDeck(slot) => select_deck(&mut next, slot, None)?,
            Command::ExpandDeck { slot, size } => expand_deck(&mut next, slot, size)?,
            Command::SaveDeck { slot, ref counts } => select_deck(&mut next, slot, Some(counts))?,
            _ => return Err(Notice::Unavailable),
        }
        if next.equipped != c.equipped || next.starter != c.starter {
            next.set_life(c.current_life(), c.rpg.recovery);
        }
        if !baylee_world_protocol::decks::usable(&next, next.starter) {
            return Err(Notice::DeckConflict);
        }
        Ok((next, notice))
    }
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
