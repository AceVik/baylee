//! Gateway for the Adventure realm. The realm owns progress and dispatches
//! simulations; only a game engine can supply a duel result. Client, worker
//! and coordinator each dial out, authenticated before the HTTP upgrade.
#![forbid(unsafe_code)]

mod access;
pub(crate) mod duel;
mod encounters;
mod queue;
mod relay;
mod routes;
mod socket;
use relay::watching;
#[cfg(test)]
mod tests;

use crate::sessions;
use access::Access;
use baylee_world_protocol::{Event, GatewayIn, Outcome, RealmOut};
use encounters::Order;
use parking_lot::Mutex;
use relay::Relay;
use serde::Serialize;
use std::sync::{Arc, atomic::Ordering};
use tokio::sync::mpsc;
use uuid::Uuid;

pub(crate) use routes::routes;
pub(crate) use socket::{PLAYER_BURST, PLAYER_RATE};
pub(crate) use watching::WatchPass;

/// Counters only, with no identity, address, queue content or credential.
/// @openapi
#[derive(Serialize)]
pub(crate) struct WorldHealth {
    /// @description The connected realm advertises readiness for player admission.
    online: bool,
    /// @description Number of connected simulation links. The realm separately verifies their content.
    workers: usize,
}

/// One optional world per gateway. No public address is needed for either
/// the coordinator or its workers.
pub(crate) struct Hub {
    access: Option<Access>,
    active: Mutex<Option<Arc<Relay>>>,
    orders: mpsc::Sender<Order>,
}

impl Hub {
    pub(crate) fn from_env() -> Result<(Self, encounters::Orders), &'static str> {
        Ok(Self::new(Access::from_env()?))
    }

    fn new(access: Option<Access>) -> (Self, encounters::Orders) {
        let (orders, rx) = encounters::Orders::channel();
        (
            Self {
                access,
                active: Mutex::default(),
                orders,
            },
            rx,
        )
    }

    fn link(&self) -> Option<Arc<Relay>> {
        self.active.lock().clone()
    }

    /// The listener remains unavailable until the authenticated realm
    /// declares itself ready. A worker can connect before that announcement.
    pub(crate) fn health(&self) -> Option<WorldHealth> {
        self.access.as_ref()?;
        let link = self.link();
        Some(WorldHealth {
            online: link
                .as_ref()
                .is_some_and(|link| link.ready.load(Ordering::Acquire)),
            workers: link.map_or(0, |link| link.workers()),
        })
    }

    /// The only account lookup available to encounter admission. Scope is
    /// the authenticated connection, not the avatar's public character ID.
    pub(crate) fn player(&self, id: Uuid) -> Option<(String, sessions::Key)> {
        self.link()?.player(id)
    }

    /// A seat credential is minted by this gateway and delivered here,
    /// never written to the relay link.
    pub(crate) fn send_player(&self, id: Uuid, event: &Event) -> bool {
        self.link().is_some_and(|link| link.send_player(id, event))
    }

    pub(crate) fn send_realm(&self, message: &GatewayIn) -> bool {
        self.link().is_some_and(|link| link.upstream.send(message))
    }

    /// Only the coordinator can address another connection or order a duel.
    /// No relay lock spans a network write, game launch or database query.
    fn dispatch(&self, link: &Relay, message: RealmOut) -> bool {
        match message {
            RealmOut::Chat {
                session,
                request,
                author,
                recipients,
            } => {
                link.audience(session, request, author, recipients);
            }
            RealmOut::Ready(ready) => {
                if ready != link.ready.swap(ready, Ordering::AcqRel) {
                    tracing::info!(ready, "world readiness changed");
                }
            }
            RealmOut::Player { session, event } => {
                if matches!(
                    event,
                    Event::Seat { .. } | Event::Watch { .. } | Event::Chat(_)
                ) {
                    return false;
                }
                link.send_player(session, &event);
            }
            RealmOut::Worker { worker, message } => {
                link.send_worker(worker, &message);
            }
            RealmOut::Disconnect { session } => link.disconnect(session),
            RealmOut::Watch { session, encounter } => {
                return self.request_watch(link, session, encounter);
            }
            RealmOut::Launch {
                encounter,
                players,
                tier,
                enemy,
                rival,
                mut reinforcements,
            } => {
                if !(1..=baylee_world_protocol::PARTY_LIMIT).contains(&players.len())
                    || reinforcements.len() >= baylee_world_protocol::PARTY_LIMIT
                {
                    return false;
                }
                let zone = rival.zone;
                reinforcements.insert(
                    0,
                    baylee_world_protocol::Reinforcement { tier, enemy, rival },
                );
                if !reinforcements.iter().all(|foe| {
                    foe.tier <= 2
                        && foe.enemy.valid()
                        && foe.rival.zone == zone
                        && foe.rival.name.valid(64)
                }) {
                    return false;
                }
                return self.order(
                    link,
                    encounter,
                    Order::Launch {
                        encounter,
                        players,
                        foe: duel::Foe::House(reinforcements),
                    },
                );
            }
            RealmOut::Duel {
                encounter,
                players,
                rivals,
            } => {
                if players[0].session == players[1].session
                    || rivals[0].zone != rivals[1].zone
                    || !rivals
                        .iter()
                        .all(baylee_world_protocol::Rival::is_character_name)
                {
                    return false;
                }
                return self.order(
                    link,
                    encounter,
                    Order::Launch {
                        encounter,
                        players: Vec::from(*players),
                        foe: duel::Foe::Duel(rivals),
                    },
                );
            }
            RealmOut::Reconcile { encounter } => {
                return self.order(link, encounter, Order::Reconcile { encounter });
            }
        }
        true
    }

    fn order(&self, link: &Relay, encounter: Uuid, order: Order) -> bool {
        if encounter.get_version_num() != 7 || encounter.get_variant() != uuid::Variant::RFC4122 {
            return false;
        }
        match self.orders.try_send(order) {
            Ok(()) => true,
            Err(mpsc::error::TrySendError::Full(Order::Watch { session, .. })) => {
                link.send_player(
                    session,
                    &Event::Notice(baylee_world_protocol::Notice::WatchUnavailable),
                );
                true
            }
            // A backlog never establishes that an encounter was lost. Ask
            // the realm to check again instead of awarding any result.
            Err(mpsc::error::TrySendError::Full(_)) => link.upstream.send(&GatewayIn::Outcome {
                encounter,
                result: Outcome::Active,
                final_life: Vec::new(),
                eliminated: Vec::new(),
            }),
            Err(mpsc::error::TrySendError::Closed(_)) => false,
        }
    }
}
