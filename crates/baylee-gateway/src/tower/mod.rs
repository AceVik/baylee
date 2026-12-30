//! Gateway execution authority; progression and records remain in the global service.
use crate::{Mutex, Shared};
use baylee_account::{Error, TowerHost};
use baylee_tower_api::host::{Claimed, Request, Response};
use std::{collections::BTreeMap, sync::Arc};
use uuid::Uuid;

mod config;
mod heartbeat;
mod launch;
mod pending;
pub(crate) mod routes;
pub(crate) use heartbeat::Heartbeat;
#[cfg(test)]
mod tests;

pub(crate) struct Tower {
    pub client: TowerHost,
    origin: String,
    starts: tokio::sync::Mutex<()>,
    pending: Mutex<pending::Claims>,
    games: Mutex<BTreeMap<String, Arc<Game>>>,
}

pub(crate) struct Game {
    run: Uuid,
    pub claimed: Claimed,
    stop: tokio::sync::watch::Sender<bool>,
}

impl Game {
    pub(crate) fn run_id(&self) -> Uuid {
        self.run
    }

    pub(crate) fn sealed(&self) {
        let _ = self.stop.send(true);
    }
}

impl Tower {
    pub(crate) fn game(&self, id: &str) -> Option<Arc<Game>> {
        self.games.lock().get(id).cloned()
    }

    pub(crate) fn ended(&self, id: &str) {
        if let Some(game) = self.games.lock().remove(id) {
            let _ = game.stop.send(true);
            self.pending.lock().remove(game.claimed.account, game.run);
        }
    }

    async fn claim(&self, account: Uuid, run: Uuid) -> Result<Claimed, Error> {
        let claim = self
            .pending
            .lock()
            .begin(account, run, std::time::Instant::now())?;
        match self
            .client
            .answered(&Request::Claim {
                account,
                run,
                claim,
            })
            .await
        {
            Ok(Response::Claimed { game }) => Ok(*game),
            Ok(_) => Err(Error::Unavailable),
            Err(refused) => {
                self.pending.lock().refused(account, run, refused);
                Err(refused.error)
            }
        }
    }

    async fn advertise(&self, state: &Shared) -> Result<routes::Availability, Error> {
        let inventory = state
            .agents
            .lock()
            .tower_inventory()
            .ok_or(Error::Unavailable)?;
        let Response::Advertised { host } = self
            .client
            .control(&Request::Advertise {
                engines: inventory.installed,
                available: if crate::maintenance::refusal(state).is_some() {
                    Vec::new()
                } else {
                    inventory.available.clone()
                },
            })
            .await?
        else {
            return Err(Error::Unavailable);
        };
        Ok(routes::Availability {
            host,
            origin: self.origin.clone(),
            engines: if crate::maintenance::refusal(state).is_some() {
                Vec::new()
            } else {
                inventory.available
            },
        })
    }
}

pub(crate) fn ended(state: &Shared, game: &str) {
    if let Some(tower) = &state.tower {
        tower.ended(game);
    }
}
