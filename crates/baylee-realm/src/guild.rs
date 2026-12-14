//! The coordinator serializes invitations, membership and chat audience.
//! Cache only the rosters with connected characters. Invitations belong to
//! exact sessions and expire even when neither side sends another command.

use crate::realm::{Player, Realm};
use baylee_realm_store::Error;
use baylee_world_protocol::{
    Event, GUILD_LIMIT, Guild, GuildCommand, GuildInvitation, GuildResult, GuildView, RealmOut,
    valid_guild_name,
};
use std::collections::BTreeMap;
use std::time::Duration;
use tokio::time::Instant;
use uuid::Uuid;

type Players = BTreeMap<Uuid, Player>;

#[derive(Debug)]
struct Offer {
    public: GuildInvitation,
    guild: Uuid,
    sender: Uuid,
    keeper: Uuid,
    expires: Instant,
}

#[derive(Default)]
pub(super) struct Guilds {
    rosters: BTreeMap<Uuid, Guild>,
    offers: BTreeMap<Uuid, Offer>,
    // Hero ids, unlike the session keys of offers. Coalesce visibility changes.
    refresh: BTreeMap<Uuid, Option<GuildResult>>,
}

impl Guilds {
    pub fn of(&self, hero: Uuid) -> Option<&Guild> {
        self.rosters.values().find(|guild| guild.contains(hero))
    }

    pub fn install(&mut self, guild: Guild) {
        for member in &guild.members {
            self.refresh.entry(member.id).or_default();
        }
        self.rosters.insert(guild.id, guild);
    }

    pub fn disconnect(&mut self, session: Uuid, hero: Uuid, players: &Players) {
        self.offers.remove(&session);
        self.refresh.remove(&hero);
        if let Some(id) = self.of(hero).map(|g| g.id) {
            self.update(id, players);
        }
    }

    fn update(&mut self, id: Uuid, players: &Players) {
        let Some(guild) = self.rosters.get(&id) else {
            return;
        };
        let mut online = false;
        for player in players.values().filter(|p| guild.contains(p.c.id)) {
            self.refresh.entry(player.c.id).or_default();
            online = true;
        }
        if !online {
            self.rosters.remove(&id);
        }
    }

    fn expire(&mut self, players: &Players, now: Instant) {
        self.offers.retain(|session, offer| {
            let Some(to) = players.get(session) else {
                return false;
            };
            let live = now < offer.expires
                && players.contains_key(&offer.sender)
                && self.rosters.get(&offer.guild).is_some_and(|g| {
                    g.members.first().is_some_and(|m| m.id == offer.keeper)
                        && g.members.len() < GUILD_LIMIT
                });
            if !live {
                self.refresh.entry(to.c.id).or_default();
            }
            live
        });
    }

    fn invite(
        &mut self,
        players: &Players,
        sender: Uuid,
        target: Uuid,
        now: Instant,
    ) -> GuildResult {
        let source = &players[&sender];
        let Some(group) = self.of(source.c.id) else {
            return GuildResult::Unavailable;
        };
        if group.members.first().is_none_or(|m| m.id != source.c.id) || self.of(target).is_some() {
            return GuildResult::Unavailable;
        }
        if group.members.len() >= GUILD_LIMIT {
            return GuildResult::Full;
        }
        let Some((&recipient, _)) = players
            .iter()
            .find(|(_, p)| p.c.id == target && p.c.zone == source.c.zone && !p.busy)
        else {
            return GuildResult::Unavailable;
        };
        if self.offers.contains_key(&recipient)
            || self.offers.values().filter(|o| o.sender == sender).count() >= 5
        {
            return GuildResult::Unavailable;
        }
        let offer = Offer {
            public: GuildInvitation {
                id: Uuid::now_v7(),
                name: group.name.clone(),
                keeper: source.identity.character_name(&source.c).to_owned(),
            },
            guild: group.id,
            sender,
            keeper: source.c.id,
            expires: now + Duration::from_secs(60),
        };
        self.offers.insert(recipient, offer);
        self.refresh.insert(target, None);
        GuildResult::Sent
    }

    fn redeem(&mut self, session: Uuid, invitation: Uuid) -> Option<Offer> {
        if self.offers.get(&session)?.public.id != invitation {
            return None;
        }
        self.offers.remove(&session)
    }

    pub fn publish(&mut self, players: &Players, now: Instant, out: &mut Vec<RealmOut>) {
        self.expire(players, now);
        if self.refresh.is_empty() {
            return;
        }
        for (&session, player) in players {
            let me = player.c.id;
            let Some(result) = self.refresh.remove(&me) else {
                continue;
            };
            let mut guild = self.of(me).cloned();
            if let Some(group) = &mut guild {
                for member in &mut group.members {
                    member.online = players.values().any(|p| p.c.id == member.id);
                }
            }
            let invitation = self.offers.get(&session).map(|o| o.public.clone());
            let event = Event::Guild(GuildView {
                me,
                guild,
                invitation,
                result,
            });
            out.push(RealmOut::Player { session, event });
        }
        self.refresh.clear();
    }
}

impl Realm<'_> {
    pub(super) async fn guild_command(
        &mut self,
        session: Uuid,
        request: GuildCommand,
        now: Instant,
    ) -> Result<(), Error> {
        self.guilds.expire(&self.players, now);
        let hero = self.players[&session].c.id;
        let result = match self.change_guild(session, request, now).await {
            Ok(result) => result,
            Err(Error::Conflict | Error::Invalid) => Some(GuildResult::Unavailable),
            Err(Error::Capacity) => Some(GuildResult::Full),
            Err(error) => return Err(error),
        };
        self.guilds.refresh.insert(hero, result);
        Ok(())
    }

    async fn change_guild(
        &mut self,
        session: Uuid,
        request: GuildCommand,
        now: Instant,
    ) -> Result<Option<GuildResult>, Error> {
        let player = &self.players[&session];
        let hero = player.c.id;
        let owner = &player.identity.owner;
        let name = player.identity.character_name(&player.c);
        let current = self.guilds.of(hero).map(|g| g.id);
        match request {
            GuildCommand::Found(title) if current.is_none() => {
                if !valid_guild_name(&title) {
                    return Ok(Some(GuildResult::InvalidName));
                }
                match self.db.found_guild(owner, hero, name, &title).await {
                    Err(Error::Conflict) => return Ok(Some(GuildResult::Taken)),
                    result => result?,
                };
                self.guilds.offers.remove(&session);
            }
            GuildCommand::Invite(target) => {
                return Ok(Some(self.guilds.invite(
                    &self.players,
                    session,
                    target,
                    now,
                )));
            }
            GuildCommand::Answer { invitation, accept } if current.is_none() => {
                let offer = self
                    .guilds
                    .redeem(session, invitation)
                    .ok_or(Error::Conflict)?;
                if !accept {
                    return Ok(None);
                }
                self.db
                    .join_guild(owner, hero, name, offer.guild, offer.keeper)
                    .await?;
            }
            GuildCommand::Leave(id) if current == Some(id) => {
                self.db.leave_guild(owner, hero, id).await?;
                if let Some(group) = self.guilds.rosters.get_mut(&id) {
                    group.members.retain(|member| member.id != hero);
                }
                self.guilds.update(id, &self.players);
                return Ok(Some(GuildResult::Left));
            }
            _ => return Err(Error::Conflict),
        }
        let roster = self.db.guild(owner, hero).await?.ok_or(Error::Corrupt)?;
        self.guilds.install(roster);
        Ok(None)
    }
}

#[cfg(test)]
mod tests;
