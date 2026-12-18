//! Ephemeral parties use connection IDs only. A guest's consent cannot
//! follow them through a logout, departure, transfer or expired invitation.
mod checks;
mod rendezvous;
use baylee_world_protocol::{Notice, PARTY_LIMIT};
use std::collections::BTreeMap;
use std::time::Duration;
use tokio::time::Instant;
use uuid::Uuid;

#[derive(Default)]
pub(super) struct Groups {
    rosters: BTreeMap<Uuid, Vec<Uuid>>,
    // One incoming offer per deciding leader. A solo player acts on their
    // own behalf.
    invites: BTreeMap<Uuid, Offer>,
    // Keyed by the actual initiator, independent of party leadership.
    proposals: BTreeMap<Uuid, checks::Proposal>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Offer {
    pub id: Uuid,
    pub leader: Uuid,
    pub size: u8,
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
    pub fn invitation(&self, session: Uuid) -> Option<&Offer> {
        self.invites.get(&session)
    }
    fn gathering(&self, leader: Uuid) -> bool {
        self.proposals.contains_key(&leader)
            || self
                .roster(leader)
                .iter()
                .any(|id| self.proposals.contains_key(id))
    }

    /// Only the two leaders can commit their rosters. Both sides retain
    /// their membership and seat order until the receiving leader agrees.
    fn can_join(&self, from: Uuid, to: Uuid) -> bool {
        let left = self.roster(from);
        let right = self.roster(to);
        from != to
            && left.first().is_none_or(|&id| id == from)
            && right.first().is_none_or(|&id| id == to)
            && left.len().max(1) + right.len().max(1) <= PARTY_LIMIT
            && !self.gathering(from)
            && !self.gathering(to)
    }

    /// Target any member in the sender's region. The caller must refresh
    /// the returned session, which can be a leader in another region.
    pub fn invite(&mut self, from: Uuid, target: Uuid, now: Instant) -> Result<Uuid, Notice> {
        let to = self.leader(target).unwrap_or(target);
        if !self.can_join(from, to) || self.invites.contains_key(&to) {
            return Err(Notice::Party);
        }
        let size = self.rosters.get(&from).map_or(1, Vec::len);
        self.invites.insert(
            to,
            Offer {
                id: Uuid::now_v7(),
                leader: from,
                size: u8::try_from(size).map_err(|_| Notice::Party)?,
                until: now + Duration::from_secs(60),
            },
        );
        Ok(to)
    }

    pub fn answer(
        &mut self,
        to: Uuid,
        from: Uuid,
        invitation: Uuid,
        accept: bool,
        now: Instant,
    ) -> Result<(), Notice> {
        if !self.invites.get(&to).is_some_and(|offer| {
            offer.id == invitation && offer.leader == from && now < offer.until
        }) {
            return Err(Notice::Party);
        }
        if !accept {
            self.invites.remove(&to);
            return Ok(());
        }
        if !self.can_join(from, to) {
            return Err(Notice::Party);
        }
        // A solo request to an existing party keeps its current leader.
        // For two solos or two parties the sender leads the new roster.
        let (leader, joining) =
            if !self.rosters.contains_key(&from) && self.rosters.contains_key(&to) {
                (to, from)
            } else {
                (from, to)
            };
        self.clear_offers(from);
        self.clear_offers(to);
        let added = self
            .rosters
            .remove(&joining)
            .unwrap_or_else(|| vec![joining]);
        self.rosters
            .entry(leader)
            .or_insert_with(|| vec![leader])
            .extend(added);
        Ok(())
    }

    fn clear_offers(&mut self, leader: Uuid) {
        self.invites
            .retain(|&to, offer| to != leader && offer.leader != leader);
    }

    pub fn cancel(&mut self, session: Uuid) {
        let leader = self.leader(session).unwrap_or(session);
        self.withdraw(session);
        self.clear_offers(leader);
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
                // Losing the leader dissolves the party. An attack by a
                // remaining member still launches, without former guests.
                for id in members {
                    if let Some(check) = self.proposals.get_mut(id) {
                        check.disband();
                    }
                }
                self.rosters.remove(&host);
            }
        }
    }

    pub fn expire(&mut self, now: Instant) -> bool {
        let before = self.invites.len();
        self.invites.retain(|_, offer| offer.until > now);
        before != self.invites.len()
    }
}

#[cfg(test)]
mod invitations;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn another_party_claiming_an_enemy_invalidates_only_matching_consent() {
        let mut groups = Groups::default();
        let now = Instant::now();
        let [a, b, c, d] = std::array::from_fn(|_| Uuid::now_v7());
        for (host, guest, enemy) in [(a, b, 7), (c, d, 8)] {
            groups.invite(host, guest, now).unwrap();
            let invitation = groups.invitation(guest).unwrap().id;
            groups.answer(guest, host, invitation, true, now).unwrap();
            groups
                .propose(host, Uuid::now_v7(), enemy, &[guest], now)
                .unwrap();
        }
        let stale = groups.proposed(a).unwrap().id;
        groups.cancel_challenges(7);
        assert!(groups.proposed(a).is_none());
        assert!(groups.vote(b, stale, true, now).is_err());
        assert_eq!(groups.proposed(c).unwrap().enemy, 8);
    }

    #[test]
    fn expired_invitations_cannot_be_replayed() {
        let mut g = Groups::default();
        let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
        let now = Instant::now();
        g.invite(a, b, now).unwrap();
        let invitation = g.invitation(b).unwrap().id;
        let late = now + Duration::from_secs(61);
        assert!(g.answer(b, a, invitation, true, late).is_err());
        assert!(g.expire(late));
        assert_eq!(g.invitation(b), None);
    }
}
