//! A trade is a single-use offer between two live sessions. Only consent to
//! these exact terms can change either inventory or purse. No escrow or partial debit.
use std::collections::BTreeMap;
use std::time::Duration;

use baylee_world_protocol::{Notice, Trade, TradeSide};
use tokio::time::Instant;
use uuid::Uuid;

use crate::{
    groups::Groups,
    player::ResultOf,
    realm::{Player, Realm},
};

#[derive(Default)]
pub(super) struct Trades(BTreeMap<Uuid, Terms>);

#[derive(Clone, Copy)]
struct Terms {
    from: Uuid,
    to: Uuid,
    give: TradeSide,
    receive: TradeSide,
    until: Instant,
}

impl Terms {
    fn includes(self, session: Uuid) -> bool {
        session == self.from || session == self.to
    }

    fn verify(self, session: Uuid, accept: bool, now: Instant) -> Result<(), Notice> {
        if now >= self.until || !self.includes(session) || (accept && session != self.to) {
            return Err(Notice::Unavailable);
        }
        Ok(())
    }

    fn project(self, id: Uuid, viewer: Uuid, peer: Uuid) -> Trade {
        let outgoing = self.from == viewer;
        Trade {
            id,
            other: peer,
            give: if outgoing { self.give } else { self.receive },
            receive: if outgoing { self.receive } else { self.give },
            outgoing,
        }
    }

    fn valid(self, groups: &Groups, players: &BTreeMap<Uuid, Player>) -> bool {
        let (Some(a), Some(b)) = (players.get(&self.from), players.get(&self.to)) else {
            return false;
        };
        // Do not probe the other player's inventory or balance until they accept.
        self.from != self.to
            && a.identity.owner != b.identity.owner
            && groups.proposed(self.from).is_none()
            && groups.proposed(self.to).is_none()
            && !a.busy
            && !b.busy
            && a.c.zone == b.c.zone
            && self.give.valid_offer(self.receive)
            && a.c.barter(self.give, self.receive).is_some()
    }
}

impl Realm<'_> {
    pub fn trade(&self, session: Uuid) -> Option<Trade> {
        let (&id, terms) = self.trades.0.iter().find(|(_, t)| t.includes(session))?;
        let peer = if session == terms.from {
            terms.to
        } else {
            terms.from
        };
        Some(terms.project(id, session, self.players.get(&peer)?.c.id))
    }

    /// Revoke on logout, travel, challenge or loss of the offered item or gold.
    pub fn prune_trades(&mut self, now: Instant) {
        let mut affected = Vec::new();
        self.trades.0.retain(|_, t| {
            if now < t.until && t.valid(&self.groups, &self.players) {
                return true;
            }
            affected.extend([t.from, t.to]);
            false
        });
        for id in affected {
            self.refresh(id);
        }
    }

    pub fn offer(
        &mut self,
        from: Uuid,
        with: Uuid,
        give: TradeSide,
        receive: TradeSide,
        now: Instant,
    ) -> Result<(), Notice> {
        let to = self.session_for(with).ok_or(Notice::Unavailable)?;
        let terms = Terms {
            from,
            to,
            give,
            receive,
            until: now + Duration::from_secs(60),
        };
        if !terms.valid(&self.groups, &self.players)
            || self.trade(from).is_some()
            || self.trade(to).is_some()
        {
            return Err(Notice::Unavailable);
        }
        self.trades.0.insert(Uuid::now_v7(), terms);
        self.refresh(from);
        self.refresh(to);
        Ok(())
    }

    pub async fn respond(
        &mut self,
        session: Uuid,
        id: Uuid,
        accept: bool,
        now: Instant,
    ) -> ResultOf<()> {
        let terms = *self.trades.0.get(&id).ok_or(Notice::Unavailable)?;
        terms.verify(session, accept, now)?;
        self.trades.0.remove(&id);
        let Terms {
            from,
            to,
            give,
            receive,
            ..
        } = terms;
        self.refresh(from);
        self.refresh(to);
        if !accept {
            return Ok(());
        }
        if !terms.valid(&self.groups, &self.players)
            || self.players[&to].c.barter(receive, give).is_none()
        {
            return Err(Notice::Unavailable.into());
        }
        self.checkpoint(from, now).await?;
        self.checkpoint(to, now).await?;
        let (a, b) = (&self.players[&from], &self.players[&to]);
        let (first, second) = self
            .db
            .exchange(
                (&a.identity.owner, &a.c),
                (&b.identity.owner, &b.c),
                give,
                receive,
            )
            .await?;
        for (person, state) in [(from, first), (to, second)] {
            if let Some(player) = self.players.get_mut(&person) {
                player.c = state;
            }
            self.notify(person, Notice::Exchanged);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::realm::Identity;
    use baylee_world_protocol::{Appearance, Character, Item, Point, Zone};

    #[test]
    fn a_direct_offer_needs_live_local_players_but_no_party_or_recipient_item() {
        let [from, to, third] = std::array::from_fn(|_| Uuid::now_v7());
        let now = Instant::now();
        let player = |session: Uuid| Player {
            identity: Identity {
                owner: session.to_string(),
                name: "Rin".into(),
            },
            c: crate::progression::create(Appearance::default(), 0, Point::default()).unwrap(),
            busy: false,
            dirty: false,
            checkpoint: now,
        };
        let mut players = BTreeMap::from([(from, player(from)), (to, player(to))]);
        assert!(players.get_mut(&from).unwrap().c.grant(Item::Boots));
        let offer = Terms {
            from,
            to,
            give: Item::Boots.into(),
            receive: Item::Band.into(),
            until: now + Duration::from_secs(60),
        };
        let mut groups = Groups::default();
        assert!(offer.valid(&groups, &players));
        assert!(players[&to].c.barter(Item::Band, Item::Boots).is_none());

        players.get_mut(&to).unwrap().c.gold = 0;
        let sale = Terms {
            receive: TradeSide::gold(1),
            ..offer
        };
        assert!(sale.valid(&groups, &players));
        assert!(players[&to].c.barter(sale.receive, sale.give).is_none());

        let gift = Terms {
            give: TradeSide::gold(1),
            receive: TradeSide::default(),
            ..offer
        };
        let demand = Terms {
            give: gift.receive,
            receive: gift.give,
            ..offer
        };
        players.get_mut(&from).unwrap().c.gold = 1;
        assert!(gift.valid(&groups, &players));
        assert!(!demand.valid(&groups, &players));
        players.get_mut(&from).unwrap().c.gold = 0;
        assert!(!gift.valid(&groups, &players));

        groups.invite(to, third, now).unwrap();
        let invitation = groups.invitation(third).unwrap().id;
        groups.answer(third, to, invitation, true, now).unwrap();
        assert!(offer.valid(&groups, &players));
        groups
            .propose(to, Uuid::now_v7(), 7, &[third], now)
            .unwrap();
        assert!(!offer.valid(&groups, &players));
        groups.leave(third);
        assert_eq!(groups.take_team(to, now), Some((7, vec![to])));
        assert!(offer.valid(&groups, &players));

        players.get_mut(&to).unwrap().busy = true;
        assert!(!offer.valid(&groups, &players));
        players.get_mut(&to).unwrap().busy = false;
        players.get_mut(&to).unwrap().c.zone = Zone::Forest;
        assert!(!offer.valid(&groups, &players));
        players.remove(&to);
        assert!(!offer.valid(&groups, &players));
    }

    #[test]
    fn only_a_live_recipient_can_commit_the_exact_reversed_terms() {
        let [from, to, other, id] = std::array::from_fn(|_| Uuid::now_v7());
        let now = Instant::now();
        let t = Terms {
            from,
            to,
            give: TradeSide {
                item: Some(Item::Boots),
                gold: 3,
            },
            receive: Item::Band.into(),
            until: now + Duration::from_secs(60),
        };
        assert!(t.verify(from, true, now).is_err());
        assert!(t.verify(other, false, now).is_err());
        assert!(t.verify(other, true, now).is_err());
        assert!(t.verify(to, true, t.until).is_err());
        t.verify(from, false, now).unwrap();
        t.verify(to, true, now).unwrap();
        let outgoing = t.project(id, from, other);
        let incoming = t.project(id, to, other);
        assert!(outgoing.outgoing && !incoming.outgoing);
        assert_eq!(outgoing.give, incoming.receive);
        assert_eq!(outgoing.receive, incoming.give);
        assert_eq!(outgoing.id, incoming.id);
    }

    #[test]
    fn both_sides_must_own_spare_gear_and_have_an_empty_target_slot() {
        let mut c = crate::progression::create(Appearance::default(), 0, Point::default()).unwrap();
        let allowed = |c: &Character| c.barter(Item::Boots, Item::Band).is_some();
        assert!(!allowed(&c));
        assert!(c.grant(Item::Boots));
        assert!(allowed(&c));
        assert!(c.set_worn(Item::Boots, true, None));
        assert!(!allowed(&c));
        assert!(c.set_worn(Item::Boots, false, None));
        assert!(c.grant(Item::Band));
        assert!(!allowed(&c));
    }
}
