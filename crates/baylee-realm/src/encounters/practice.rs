//! A challenge belongs to two live sessions and the two visible characters.
//! Consent creates a reservation. No player can start one by guessing an ID.
use super::{Frozen, Realm, ResultOf};
use baylee_world_protocol::{DuelInvitation, Event, Notice, Outcome, RealmOut, Rival, Words, near};
use std::{collections::BTreeMap, time::Duration};
use tokio::time::Instant;
use uuid::Uuid;

const WINDOW: Duration = Duration::from_secs(30);

#[derive(Clone, Copy)]
struct Offer {
    id: Uuid,
    challenger: Uuid,
    characters: [Uuid; 2],
    until: Instant,
}

#[derive(Default)]
pub(crate) struct Invitations {
    // Keyed by the sole session that can accept.
    offers: BTreeMap<Uuid, Offer>,
    cooldown: BTreeMap<Uuid, Instant>,
}

impl Invitations {
    fn offer(
        &mut self,
        from: Uuid,
        to: Uuid,
        characters: [Uuid; 2],
        now: Instant,
    ) -> Result<Uuid, Notice> {
        if from == to || characters[0] == characters[1] {
            return Err(Notice::Unavailable);
        }
        let pair = [from, to];
        if self.cooldown.get(&from).is_some_and(|until| *until > now)
            || self
                .offers
                .iter()
                .any(|(guest, offer)| pair.contains(guest) || pair.contains(&offer.challenger))
        {
            return Err(Notice::Busy);
        }
        let until = now + WINDOW;
        let id = Uuid::now_v7();
        self.offers.insert(
            to,
            Offer {
                id,
                challenger: from,
                characters,
                until,
            },
        );
        self.cooldown.insert(from, until);
        Ok(id)
    }

    fn take(&mut self, guest: Uuid, avatar: Uuid, id: Uuid) -> Result<Offer, Notice> {
        match self.offers.entry(guest) {
            std::collections::btree_map::Entry::Occupied(entry)
                if entry.get().id == id && entry.get().characters[0] == avatar =>
            {
                Ok(entry.remove())
            }
            _ => Err(Notice::Unavailable),
        }
    }
}

impl Realm<'_> {
    fn duelists(&self, from: Uuid, to: Uuid) -> Result<[Uuid; 2], Notice> {
        let a = self.players.get(&from).ok_or(Notice::Unavailable)?;
        let b = self.players.get(&to).ok_or(Notice::Unavailable)?;
        if a.identity.owner == b.identity.owner || a.c.zone != b.c.zone {
            return Err(Notice::Unavailable);
        }
        if a.busy
            || b.busy
            || [from, to]
                .iter()
                .any(|&id| self.groups.proposed(id).is_some() || self.trade(id).is_some())
        {
            return Err(Notice::Busy);
        }
        if !near(a.c.at, b.c.at) || !self.world.zone(a.c.zone).traversable(a.c.at, b.c.at) {
            return Err(Notice::TooFar);
        }
        Ok([a.c.id, b.c.id])
    }

    fn live_duel(&self, guest: Uuid, offer: Offer, now: Instant) -> bool {
        now < offer.until && self.duelists(offer.challenger, guest) == Ok(offer.characters)
    }

    pub(crate) fn prune_duels(&mut self, now: Instant) {
        self.duels
            .cooldown
            .retain(|id, until| *until > now && self.players.contains_key(id));
        if self.duels.offers.is_empty() {
            return;
        }
        let closed: Vec<_> = self
            .duels
            .offers
            .iter()
            .filter_map(|(&guest, &offer)| (!self.live_duel(guest, offer, now)).then_some(guest))
            .collect();
        for guest in closed {
            self.duels.offers.remove(&guest);
            if self.players.contains_key(&guest) {
                self.send(guest, Event::DuelInvitation(None));
            }
        }
    }

    pub(crate) fn challenge_player(
        &mut self,
        from: Uuid,
        avatar: Uuid,
        now: Instant,
    ) -> Result<(), Notice> {
        self.prune_duels(now);
        let to = self.session_for(avatar).ok_or(Notice::Unavailable)?;
        let characters = self.duelists(from, to)?;
        let mut from_member = self.member(from).ok_or(Notice::Unavailable)?;
        from_member.ready = false;
        let id = self.duels.offer(from, to, characters, now)?;
        self.send(
            to,
            Event::DuelInvitation(Some(DuelInvitation {
                id,
                challenger: from_member,
            })),
        );
        self.notify(from, Notice::DuelSent);
        Ok(())
    }

    pub(crate) async fn answer_duel(
        &mut self,
        guest: Uuid,
        avatar: Uuid,
        invitation: Uuid,
        accept: bool,
        now: Instant,
    ) -> ResultOf<()> {
        let offer = self.duels.take(guest, avatar, invitation)?;
        self.send(guest, Event::DuelInvitation(None));
        if !self.live_duel(guest, offer, now) {
            return Err(Notice::Unavailable.into());
        }
        if !accept {
            self.notify(offer.challenger, Notice::DuelDeclined);
            return Ok(());
        }
        let pair = [offer.challenger, guest];
        let rivals = pair.map(|session| {
            let p = &self.players[&session];
            let name = p.identity.character_name(&p.c).to_owned();
            Rival {
                zone: p.c.zone,
                name: Words {
                    de: name.clone(),
                    en: name,
                },
            }
        });
        let Frozen { snapshots, players } = self.freeze(&pair, now).await?;
        let players = players.try_into().map_err(|_| Notice::Unavailable)?;
        let encounter = Uuid::now_v7();
        self.db.reserve_duel_at(encounter, &snapshots).await?;
        self.depart(encounter, &pair, snapshots, None, now);
        self.out.push(RealmOut::Duel {
            encounter,
            players: Box::new(players),
            rivals,
        });
        self.refresh_all();
        Ok(())
    }
}

pub(super) fn result(outcome: Outcome, challenger: bool) -> Notice {
    match (outcome, challenger) {
        (Outcome::Victory, true) | (Outcome::Defeat, false) => Notice::DuelWon,
        (Outcome::Defeat, true) | (Outcome::Victory, false) => Notice::DuelLost,
        (Outcome::Draw, _) => Notice::DuelDraw,
        _ => Notice::Interrupted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_invited_session_can_answer_the_named_challenger_once() {
        let now = Instant::now();
        let mut invitations = Invitations::default();
        let [a, b, alice, bob] = std::array::from_fn(|_| Uuid::now_v7());
        let id = invitations.offer(a, b, [alice, bob], now).unwrap();
        assert!(invitations.take(a, alice, id).is_err());
        assert!(invitations.take(b, a, id).is_err());
        assert!(invitations.offer(b, a, [bob, alice], now).is_err());
        assert_eq!(invitations.take(b, alice, id).unwrap().challenger, a);
        assert!(invitations.take(b, alice, id).is_err());
        assert!(invitations.offer(a, b, [alice, bob], now).is_err());
        let retry = invitations.offer(a, b, [alice, bob], now + WINDOW).unwrap();
        assert_ne!(id, retry);
        assert!(invitations.take(b, alice, id).is_err());
        assert_eq!(invitations.take(b, alice, retry).unwrap().challenger, a);
    }

    #[test]
    fn the_same_result_is_read_from_each_players_side() {
        for (outcome, notices) in [
            (Outcome::Victory, [Notice::DuelWon, Notice::DuelLost]),
            (Outcome::Defeat, [Notice::DuelLost, Notice::DuelWon]),
            (Outcome::Draw, [Notice::DuelDraw; 2]),
            (Outcome::Aborted, [Notice::Interrupted; 2]),
        ] {
            assert_eq!([true, false].map(|first| result(outcome, first)), notices);
        }
    }
}
