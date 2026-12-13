//! Ephemeral parties use connection IDs only. Consent cannot cross a logout,
//! roster change, zone transfer or the end of the ready check.
use baylee_world_protocol::{Notice, PARTY_LIMIT};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;
use tokio::time::Instant;
use uuid::Uuid;

#[derive(Default)]
pub(super) struct Groups {
    rosters: BTreeMap<Uuid, Vec<Uuid>>,
    invites: BTreeMap<Uuid, (Uuid, Instant)>,
    proposals: BTreeMap<Uuid, Proposal>,
}

struct Proposal {
    enemy: u16,
    ready: BTreeSet<Uuid>,
    until: Instant,
}

impl Groups {
    fn leader(&self, session: Uuid) -> Option<Uuid> {
        self.rosters
            .iter()
            .find(|(_, roster)| roster.contains(&session))
            .map(|(&id, _)| id)
    }
    pub fn roster(&self, session: Uuid) -> &[Uuid] {
        self.leader(session)
            .and_then(|id| self.rosters.get(&id))
            .map_or(&[], Vec::as_slice)
    }
    pub fn invitation(&self, session: Uuid) -> Option<Uuid> {
        self.invites.get(&session).map(|p| p.0)
    }
    pub fn proposed(&self, session: Uuid) -> Option<u16> {
        self.leader(session)
            .and_then(|id| self.proposals.get(&id))
            .map(|p| p.enemy)
    }
    pub fn ready(&self, session: Uuid) -> bool {
        self.leader(session)
            .and_then(|id| self.proposals.get(&id))
            .is_some_and(|p| p.ready.contains(&session))
    }

    pub fn invite(&mut self, host: Uuid, guest: Uuid, now: Instant) -> Result<(), Notice> {
        if host == guest
            || self.leader(guest).is_some()
            || self.leader(host).is_some_and(|id| id != host)
            || self.roster(host).len() >= PARTY_LIMIT
            || self.proposals.contains_key(&host)
            || self.invites.contains_key(&guest)
        {
            return Err(Notice::Party);
        }
        self.invites
            .insert(guest, (host, now + Duration::from_secs(60)));
        Ok(())
    }

    pub fn answer(
        &mut self,
        guest: Uuid,
        host: Uuid,
        accept: bool,
        now: Instant,
    ) -> Result<(), Notice> {
        if !self
            .invites
            .get(&guest)
            .is_some_and(|&(id, until)| id == host && now < until)
        {
            return Err(Notice::Party);
        }
        self.invites.remove(&guest);
        if !accept {
            return Ok(());
        }
        if self.leader(guest).is_some()
            || self.leader(host).is_some_and(|id| id != host)
            || self.roster(host).len() >= PARTY_LIMIT
            || self.proposals.contains_key(&host)
        {
            return Err(Notice::Party);
        }
        self.invites
            .retain(|&id, (leader, _)| *leader != guest && id != host);
        let roster = self.rosters.entry(host).or_insert_with(|| vec![host]);
        roster.push(guest);
        if roster.len() == PARTY_LIMIT {
            self.invites.retain(|_, (id, _)| *id != host);
        }
        Ok(())
    }

    pub fn cancel(&mut self, session: Uuid) {
        if let Some(host) = self.leader(session) {
            self.proposals.remove(&host);
        }
        self.invites
            .retain(|&guest, (leader, _)| guest != session && *leader != session);
    }

    pub fn leave(&mut self, session: Uuid) {
        self.cancel(session);
        if let Some(host) = self.leader(session) {
            let members = self
                .rosters
                .get_mut(&host)
                .expect("leader came from this roster");
            members.retain(|id| *id != session);
            if host == session || members.len() < 2 {
                self.rosters.remove(&host);
            }
        }
    }

    pub fn propose(&mut self, host: Uuid, enemy: u16, now: Instant) -> Result<(), Notice> {
        if self.leader(host) != Some(host) || self.proposals.contains_key(&host) {
            return Err(Notice::Party);
        }
        self.invites.retain(|_, (id, _)| *id != host);
        self.proposals.insert(
            host,
            Proposal {
                enemy,
                ready: BTreeSet::from([host]),
                until: now + Duration::from_secs(30),
            },
        );
        Ok(())
    }

    /// The caller rechecks zone and proximity for the whole party before
    /// reserving. Consume a unanimous vote even on a later launch failure.
    pub fn vote(
        &mut self,
        session: Uuid,
        yes: bool,
        now: Instant,
    ) -> Result<Option<(Uuid, u16)>, Notice> {
        let host = self.leader(session).ok_or(Notice::Party)?;
        let p = self.proposals.get_mut(&host).ok_or(Notice::Party)?;
        if !yes || now >= p.until {
            self.proposals.remove(&host);
            return Ok(None);
        }
        p.ready.insert(session);
        if p.ready.len() == self.rosters[&host].len() {
            let enemy = p.enemy;
            self.proposals.remove(&host);
            Ok(Some((host, enemy)))
        } else {
            Ok(None)
        }
    }

    pub fn expire(&mut self, now: Instant) -> bool {
        let before = self.invites.len() + self.proposals.len();
        self.invites.retain(|_, (_, until)| *until > now);
        self.proposals.retain(|_, p| p.until > now);
        before != self.invites.len() + self.proposals.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_member_must_consent_to_the_same_encounter() {
        let mut g = Groups::default();
        let now = Instant::now();
        let [a, b, c, d, e] = std::array::from_fn(|_| Uuid::now_v7());
        for other in [b, c, d] {
            g.invite(a, other, now).unwrap();
            g.answer(other, a, true, now).unwrap();
        }
        assert!(g.invite(a, e, now).is_err());
        assert!(g.propose(b, 7, now).is_err());
        g.propose(a, 7, now).unwrap();
        for other in [b, b, d] {
            assert_eq!(g.vote(other, true, now), Ok(None));
        }
        assert_eq!(g.vote(c, true, now), Ok(Some((a, 7))));
        assert!(g.vote(c, true, now).is_err());
        g.propose(a, 8, now).unwrap();
        g.leave(c);
        assert!(g.vote(b, true, now).is_err());
        assert_eq!(g.roster(b), &[a, b, d]);
        g.leave(a);
        assert!(g.roster(d).is_empty());
    }
    #[test]
    fn expired_invitations_cannot_be_replayed() {
        let mut g = Groups::default();
        let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
        let now = Instant::now();
        g.invite(a, b, now).unwrap();
        let late = now + Duration::from_secs(61);
        assert!(g.answer(b, a, true, late).is_err());
        assert!(g.expire(late));
        assert_eq!(g.invitation(b), None);
    }
}
