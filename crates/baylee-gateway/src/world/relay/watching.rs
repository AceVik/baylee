//! A realm can grant a look at one running world table to one of its
//! connected player sockets. The opaque generation stays inside the gateway.
//! The client buys its usual one-use ticket with its own authenticated login.
use super::{Relay, Route};
use crate::{Shared, lobby::LobbyState, sessions, world::Hub};
use baylee_world_protocol::{Event, Notice};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;
use uuid::Uuid;

const WINDOW: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WatchPass {
    route: Uuid,
    generation: Uuid,
}

struct Offer {
    game: String,
    generation: Uuid,
    deadline: Instant,
}

#[derive(Default)]
pub(super) struct Admission {
    offer: Option<Offer>,
    // Removing the world socket also closes its private spectator stream.
    active: Option<oneshot::Sender<()>>,
}

impl Route {
    fn permitted(&self, game: &str, account: &str, key: &[u8], now: Instant) -> Option<Uuid> {
        let live = self.live.as_ref()?;
        let offer = self.watching.offer.as_ref()?;
        (now < offer.deadline
            && offer.game == game
            && live.stands(sessions::now())
            && live.account() == account
            && live.key() == key)
            .then_some(offer.generation)
    }
}

impl Relay {
    fn offer_watch(&self, id: Uuid, game: String, deadline: Instant) -> bool {
        let mut routes = self.routes.lock();
        let Some(route) = routes.get_mut(&id) else {
            return false;
        };
        if deadline <= Instant::now()
            || route
                .live
                .as_ref()
                .is_none_or(|live| !live.stands(sessions::now()))
            || route
                .watching
                .active
                .as_ref()
                .is_some_and(|open| !open.is_closed())
        {
            return false;
        }
        let offer = Offer {
            game: game.clone(),
            generation: Uuid::now_v7(),
            deadline,
        };
        if !route.queue.send(&Event::Watch { game }) {
            return false;
        }
        route.watching.offer = Some(offer);
        true
    }
}

impl Hub {
    pub(in crate::world) fn request_watch(
        &self,
        link: &Relay,
        session: Uuid,
        encounter: Uuid,
    ) -> bool {
        // A late approval can race the player's departure. Discard it
        // without breaking the other connections sharing this relay.
        if link.player(session).is_none() {
            return true;
        }
        self.order(
            link,
            encounter,
            crate::world::Order::Watch {
                session,
                encounter,
                requested: Instant::now(),
            },
        )
    }

    /// Resolve a live world admission when purchasing the ordinary ticket.
    pub(crate) fn watch_pass(&self, game: &str, account: &str, key: &[u8]) -> Option<WatchPass> {
        let link = self.link()?;
        let now = Instant::now();
        link.routes.lock().iter().find_map(|(&id, route)| {
            route
                .permitted(game, account, key, now)
                .map(|generation| WatchPass {
                    route: id,
                    generation,
                })
        })
    }

    /// Check again after session, moderation and terms resolution, then
    /// consume once. An earlier ticket cannot use a later authorization.
    pub(crate) fn open_watch(
        &self,
        game: &str,
        account: &str,
        key: &[u8],
        pass: WatchPass,
    ) -> Option<oneshot::Receiver<()>> {
        let link = self.link()?;
        let mut routes = link.routes.lock();
        let route = routes.get_mut(&pass.route)?;
        if route.permitted(game, account, key, Instant::now())? != pass.generation {
            return None;
        }
        route.watching.offer = None;
        let (cancel, closed) = oneshot::channel();
        route.watching.active = Some(cancel);
        Some(closed)
    }
}

/// Ordered behind launch. Resolve the coordinator's opaque encounter ID
/// exclusively against live world bindings, never arbitrary lobby tables.
pub(in crate::world) fn authorize(
    state: &Shared,
    session: Uuid,
    encounter: Uuid,
    requested: Instant,
) {
    let Some(link) = state.world.link() else {
        return;
    };
    let Some((account, _)) = link.player(session) else {
        return;
    };
    let game = {
        let lobby = state.lobby.lock();
        lobby
            .games
            .values()
            .find(|table| {
                table
                    .world
                    .as_ref()
                    .is_some_and(|bound| bound.encounter == encounter)
                    && table.state == LobbyState::Playing
                    && !table.record_finalizing
                    && table
                        .seats
                        .iter()
                        .all(|seat| seat.account_id.as_ref() != Some(&account))
            })
            .map(|table| table.id.clone())
    };
    if !game.is_some_and(|game| link.offer_watch(session, game, requested + WINDOW)) {
        link.send_player(session, &Event::Notice(Notice::WatchUnavailable));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::relay::Principal;

    #[test]
    fn an_invitation_is_bound_to_login_link_game_and_deadline() {
        let (hub, _orders) = Hub::new(None);
        let (link, _upstream) = Relay::new();
        *hub.active.lock() = Some(link.clone());
        link.ready.store(true, std::sync::atomic::Ordering::Release);
        let key = [1; 32];
        let account = Uuid::now_v7().to_string();
        let live = sessions::Book::default()
            .open_local(key.to_vec(), &account, sessions::now())
            .unwrap();
        let (peer, _inbox, _cancelled) = link
            .attach(Principal::Player {
                live,
                name: "Rae".into(),
                tag: "0001".into(),
                guest: false,
            })
            .unwrap();
        let game = Uuid::now_v7().to_string();
        let offer = || {
            assert!(link.offer_watch(peer.id, game.clone(), Instant::now() + WINDOW));
            hub.watch_pass(&game, &account, &key).unwrap()
        };
        assert!(hub.watch_pass(&game, &account, &key).is_none());
        let expired = offer();
        assert!(hub.watch_pass(&game, "wrong", &key).is_none());
        assert!(hub.watch_pass(&game, &account, &[2; 32]).is_none());
        assert!(hub.watch_pass("other", &account, &key).is_none());
        link.routes
            .lock()
            .get_mut(&peer.id)
            .unwrap()
            .watching
            .offer
            .as_mut()
            .unwrap()
            .deadline = Instant::now();
        assert!(hub.watch_pass(&game, &account, &key).is_none());
        assert!(hub.open_watch(&game, &account, &key, expired).is_none());
        let pass = offer();
        assert!(hub.open_watch(&game, &account, &key, expired).is_none());
        assert!(hub.open_watch(&game, "wrong", &key, pass).is_none());
        assert!(hub.open_watch(&game, &account, &[2; 32], pass).is_none());
        let mut ended = hub.open_watch(&game, &account, &key, pass).unwrap();
        assert!(hub.open_watch(&game, &account, &key, pass).is_none());
        assert!(hub.watch_pass(&game, &account, &key).is_none());
        drop(peer);
        assert!(matches!(
            ended.try_recv(),
            Err(oneshot::error::TryRecvError::Closed)
        ));
    }
}
