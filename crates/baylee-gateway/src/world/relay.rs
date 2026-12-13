//! One routing table per authenticated realm socket. Peers hold an Arc to
//! their original table; even a late callback cannot reach its replacement.
use super::{
    access,
    queue::{Departure, Inbox, Queue},
};
use crate::sessions::{self, Live};
use baylee_world_protocol::{Event, GatewayIn, WorkerDown};
use parking_lot::Mutex;
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use tokio::sync::oneshot;
use uuid::Uuid;

const PLAYER_LINKS: usize = 160;
const WORKER_LINKS: usize = 16;

pub(super) enum Principal {
    Player { live: Arc<Live>, name: String },
    Worker,
}

struct Route {
    // Only the gateway can bind a player socket to an account/session. A
    // worker has no player identity and can never receive a seat.
    live: Option<Arc<Live>>,
    queue: Queue,
    _cancel: oneshot::Sender<()>,
    departure: Departure,
}

pub(super) struct Relay {
    pub upstream: Queue,
    pub ready: AtomicBool,
    routes: Mutex<BTreeMap<Uuid, Route>>,
}

impl Relay {
    pub fn new() -> (Arc<Self>, Inbox) {
        let (upstream, inbox) = Queue::channel(1024, 8 * 1024 * 1024);
        (
            Arc::new(Self {
                upstream,
                ready: AtomicBool::new(false),
                routes: Mutex::default(),
            }),
            inbox,
        )
    }

    pub fn workers(&self) -> usize {
        self.routes
            .lock()
            .values()
            .filter(|route| route.live.is_none())
            .count()
    }

    /// The connection and its departure are registered under the same lock.
    /// No reply can overtake registration, even when the realm runs locally.
    pub fn attach(
        self: &Arc<Self>,
        principal: Principal,
    ) -> Option<(Peer, Inbox, oneshot::Receiver<()>)> {
        let mut routes = self.routes.lock();
        let id = Uuid::now_v7();
        let (live, departure) = match principal {
            Principal::Player { live, name } => {
                if !self.ready.load(Ordering::Acquire)
                    || !live.stands(sessions::now())
                    || routes.values().filter(|route| route.live.is_some()).count() >= PLAYER_LINKS
                {
                    return None;
                }
                let departure = self.upstream.departure(&GatewayIn::Leave { session: id })?;
                let join = GatewayIn::Join {
                    session: id,
                    owner: access::owner(&live)?,
                    name,
                };
                if !self.upstream.send(&join) {
                    return None;
                }
                (Some(live), departure)
            }
            Principal::Worker => {
                if routes.values().filter(|route| route.live.is_none()).count() >= WORKER_LINKS {
                    return None;
                }
                (
                    None,
                    self.upstream.departure(&GatewayIn::Lost { worker: id })?,
                )
            }
        };
        let (queue, inbox) = Queue::channel(32, 512 * 1024);
        let (cancel, cancelled) = oneshot::channel();
        routes.insert(
            id,
            Route {
                live: live.clone(),
                queue,
                _cancel: cancel,
                departure,
            },
        );
        Some((
            Peer {
                id,
                relay: self.clone(),
                live,
            },
            inbox,
            cancelled,
        ))
    }

    /// Queue refusal is terminal for that peer. The reserved departure also
    /// revokes the route, so data arriving after this point cannot be relayed.
    pub fn disconnect(&self, id: Uuid) {
        if let Some(route) = self.routes.lock().remove(&id) {
            route.departure.send();
        }
    }

    fn send(&self, id: Uuid, player: bool, value: &impl serde::Serialize) -> bool {
        let mut routes = self.routes.lock();
        let Some(route) = routes.get(&id) else {
            return false;
        };
        if player != route.live.is_some() {
            return false;
        }
        if route
            .live
            .as_ref()
            .is_none_or(|live| live.stands(sessions::now()))
            && route.queue.send(value)
        {
            return true;
        }
        if let Some(route) = routes.remove(&id) {
            route.departure.send();
        }
        false
    }

    pub fn send_player(&self, id: Uuid, event: &Event) -> bool {
        self.send(id, true, event)
    }

    pub fn send_worker(&self, id: Uuid, message: &WorkerDown) -> bool {
        self.send(id, false, message)
    }

    pub fn player(&self, id: Uuid) -> Option<(String, Vec<u8>)> {
        let routes = self.routes.lock();
        let live = routes.get(&id)?.live.as_ref()?;
        live.stands(sessions::now())
            .then(|| (live.account().to_owned(), live.key().to_vec()))
    }
}

/// Dropping an upgraded socket or cancelling its future withdraws its route.
pub(super) struct Peer {
    pub id: Uuid,
    pub relay: Arc<Relay>,
    pub live: Option<Arc<Live>>,
}

impl Peer {
    /// Identity is attached here, never read from the body. A client/worker
    /// cannot speak the envelope protocol of the trusted realm connection.
    pub fn forward(&self, text: &str) -> bool {
        let message = if let Some(live) = &self.live {
            if !live.stands(sessions::now()) || text.len() > baylee_world_protocol::MAX_CLIENT {
                return false;
            }
            let Ok(command) = serde_json::from_str(text) else {
                return false;
            };
            GatewayIn::Input {
                session: self.id,
                command,
            }
        } else {
            let Ok(message) = serde_json::from_str(text) else {
                return false;
            };
            GatewayIn::Worker {
                worker: self.id,
                message,
            }
        };
        // Departures and inputs are ordered even if the realm concurrently
        // removes this route after a slow downstream write.
        let routes = self.relay.routes.lock();
        routes.contains_key(&self.id) && self.relay.upstream.send(&message)
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        self.relay.disconnect(self.id);
    }
}
