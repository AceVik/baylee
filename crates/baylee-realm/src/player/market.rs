//! Buyout market. The shared store escrows each item and seller balance.
//! Never apply a speculative change to a live player before commit.
use super::{Realm, ResultOf};
use baylee_realm_store::Error;
use baylee_world_protocol::{Event, MarketCommand, Notice, Zone};
use tokio::time::Instant;
use uuid::Uuid;

impl Realm<'_> {
    pub(super) async fn market_command(
        &mut self,
        session: Uuid,
        action: MarketCommand,
        now: Instant,
    ) -> ResultOf<()> {
        if self.players[&session].c.zone != Zone::Town {
            return Err(Notice::TooFar.into());
        }
        if self.groups.proposed(session).is_some() {
            return Err(Notice::Busy.into());
        }
        self.checkpoint(session, now).await?;
        let p = &self.players[&session];
        let browse = matches!(action, MarketCommand::Browse);
        match self.db.market(&p.identity.owner, &p.c, action).await {
            Ok((next, view)) => {
                if !browse {
                    self.players.get_mut(&session).ok_or(Notice::Unavailable)?.c = next;
                    self.prune_trades(now);
                    self.refresh(session);
                }
                self.send(session, Event::Market(view));
                Ok(())
            }
            Err(Error::Conflict | Error::Invalid | Error::Capacity) if !browse => {
                // A competing purchase can consume an offer between frames.
                // Re-read without replaying the rejected change.
                let (_, view) = self
                    .db
                    .market(&p.identity.owner, &p.c, MarketCommand::Browse)
                    .await?;
                self.send(session, Event::Market(view));
                Err(Notice::Unavailable.into())
            }
            Err(error) => Err(error.into()),
        }
    }
}
