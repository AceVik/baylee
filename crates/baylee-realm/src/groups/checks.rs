//! One short-lived offer per free guest. A refusal removes just that guest.
//! The host is committed from the start, even if nobody else opts in.
use super::{Duration, Groups, Instant, Notice, Uuid};
use baylee_world_protocol::{JOIN_SECONDS, ReadyCheck};

pub(super) struct Proposal {
    check: ReadyCheck,
    // Roster order, never response order. A declined guest is removed.
    guests: Vec<(Uuid, bool)>,
    until: Instant,
}

impl Proposal {
    pub(super) fn disband(&mut self) {
        self.guests.clear();
    }

    fn finished(&self, now: Instant) -> bool {
        self.until <= now || self.guests.iter().all(|&(_, joined)| joined)
    }

    fn status(&self, session: Uuid) -> Option<bool> {
        self.guests
            .iter()
            .find(|&&(id, _)| id == session)
            .map(|&(_, joined)| joined)
    }
}

impl Groups {
    fn proposal(&self, session: Uuid) -> Option<(Uuid, &Proposal)> {
        if self.proposals.is_empty() {
            return None;
        }
        if let Some(check) = self.proposals.get(&session) {
            return Some((session, check));
        }
        self.roster(session).iter().find_map(|&host| {
            let check = self.proposals.get(&host)?;
            check.status(session).map(|_| (host, check))
        })
    }

    /// Only confirmed participants are locked. An unanswered invitation
    /// never interrupts walking, trading, following or another encounter.
    pub fn proposed(&self, session: Uuid) -> Option<ReadyCheck> {
        let (host, p) = self.proposal(session)?;
        (host == session || p.status(session) == Some(true)).then_some(p.check)
    }

    pub fn invited(&self, session: Uuid) -> bool {
        self.proposal(session).is_some()
    }

    pub fn prompt(&self, session: Uuid, now: Instant) -> Option<ReadyCheck> {
        let (_, p) = self.proposal(session)?;
        if self.roster(session).is_empty() || p.until <= now {
            return None;
        }
        let time = p.until.duration_since(now);
        let seconds = (time.as_secs() + u64::from(time.subsec_nanos() > 0))
            .min(u64::from(JOIN_SECONDS)) as u8;
        Some(ReadyCheck { seconds, ..p.check })
    }

    /// A concurrent check in another part of the zone has its own answers.
    pub fn ready_for(&self, viewer: Uuid, member: Uuid) -> bool {
        self.proposal(viewer)
            .is_some_and(|(host, p)| member == host || p.status(member) == Some(true))
    }

    pub fn pending_enemy(&self, enemy: u16) -> bool {
        self.proposals.values().any(|p| p.check.enemy == enemy)
    }

    /// No outstanding consent can follow an enemy into its next life.
    pub fn cancel_challenges(&mut self, enemy: u16) {
        self.proposals.retain(|_, p| p.check.enemy != enemy);
    }

    pub(super) fn withdraw(&mut self, session: Uuid) {
        if let Some((host, _)) = self.proposal(session) {
            if host == session {
                self.proposals.remove(&host);
            } else if let Some(p) = self.proposals.get_mut(&host) {
                p.guests.retain(|&(id, _)| id != session);
            }
        }
    }

    pub fn propose(
        &mut self,
        host: Uuid,
        initiator: Uuid,
        enemy: u16,
        available: &[Uuid],
        now: Instant,
    ) -> Result<(), Notice> {
        let leader = self.leader(host).ok_or(Notice::Party)?;
        let guests: Vec<_> = self
            .roster(host)
            .iter()
            .copied()
            .filter(|&id| id != host && available.contains(&id) && !self.invited(id))
            .map(|id| (id, false))
            .collect();
        if guests.is_empty()
            || guests.len() != available.len()
            || self.invited(host)
            || self.pending_enemy(enemy)
        {
            return Err(Notice::Party);
        }
        self.clear_offers(leader);
        self.proposals.insert(
            host,
            Proposal {
                check: ReadyCheck {
                    initiator,
                    seconds: JOIN_SECONDS,
                    id: Uuid::now_v7(),
                    enemy,
                },
                guests,
                until: now + Duration::from_secs(u64::from(JOIN_SECONDS)),
            },
        );
        Ok(())
    }

    pub fn inviter(&self, guest: Uuid, check: Uuid, now: Instant) -> Result<Uuid, Notice> {
        let (host, p) = self.proposal(guest).ok_or(Notice::Party)?;
        if p.check.id != check || now >= p.until || p.status(guest) != Some(false) {
            return Err(Notice::Party);
        }
        Ok(host)
    }

    pub fn vote(
        &mut self,
        session: Uuid,
        check: Uuid,
        yes: bool,
        now: Instant,
    ) -> Result<Option<Uuid>, Notice> {
        let host = self.inviter(session, check, now)?;
        let p = self.proposals.get_mut(&host).ok_or(Notice::Party)?;
        if yes {
            let (_, answer) = p
                .guests
                .iter_mut()
                .find(|(id, _)| *id == session)
                .ok_or(Notice::Party)?;
            *answer = true;
        } else {
            p.guests.retain(|&(id, _)| id != session);
        }
        Ok(p.finished(now).then_some(host))
    }

    /// Timeouts and departed guests are handled even on a silent zone.
    pub fn due(&self, now: Instant) -> Vec<Uuid> {
        self.proposals
            .iter()
            .filter_map(|(&host, p)| p.finished(now).then_some(host))
            .collect()
    }

    /// Consume once, before the final eligibility and reservation checks.
    pub fn take_team(&mut self, host: Uuid, now: Instant) -> Option<(u16, Vec<Uuid>)> {
        if !self.proposals.get(&host)?.finished(now) {
            return None;
        }
        let p = self.proposals.remove(&host)?;
        let mut team = vec![host];
        team.extend(
            p.guests
                .into_iter()
                .filter_map(|(id, yes)| yes.then_some(id)),
        );
        Some((p.check.enemy, team))
    }
}

#[cfg(test)]
mod tests;
