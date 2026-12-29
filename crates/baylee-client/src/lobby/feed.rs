//! The lobby's live listing: one socket, pushed at, instead of a question
//! asked twice a second.
//!
//! The list a player is looking at changes because *somebody else* did
//! something — sat down, said they were ready, closed a room. Polling for that
//! is a request per client per two seconds, every one of which answers "no
//! change", and it still shows the news two seconds late. `/lobby/ws` sends
//! the page this client is reading whenever anything in the lobby moves.
//!
//! What the socket is opened for is the *query*, not just the account: a
//! search and a page are part of the subscription, so typing in the search box
//! re-dials. That is why the URL is built from the same [`GameQuery`] the HTTP
//! path uses — a socket answering a different question than the Refresh button
//! would be the worst of both.
//!
//! Every dial first buys a ticket with the session (#294), so the session
//! never rides in the socket's address; see
//! [`baylee_client_core::wsticket`] for the sequence and its retries.

#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use baylee_client_core::wsticket::{Socket as TicketSocket, Step, TicketDial};

/// How long to wait before dialling again after a socket failed.
///
/// A gateway that is down is down for longer than this, and the cost of being
/// wrong is one connection attempt — while a client that never re-dials shows
/// a stale lobby with no sign that it is stale.
const REDIAL_SECS: f32 = 4.0;

/// The same at a table, where nobody waits for the list.
const ASIDE_SECS: f32 = 20.0;

/// The push socket, and what it was opened for.
#[derive(Resource, Default)]
pub(super) struct Feed {
    /// The live socket, once there is one.
    ///
    /// Behind a `Mutex` only to be `Sync`, which a Bevy resource must be:
    /// `ewebsock`'s receiver is a plain channel. Nothing else contends for
    /// it — one system touches it, once a frame.
    link: Mutex<Option<Link>>,
    /// The session and query the socket was opened for. A change here
    /// is what makes it re-dial.
    asked: Option<(u64, GameQuery)>,
    /// The ticket request of the dial under way, if one is waiting.
    pending: Option<crate::net::PendingTicket>,
    /// Where the dial under way stands; `None` between dials.
    dial: Option<TicketDial>,
    /// The gateway epoch the dial began in, so a session refused on a
    /// gateway this lobby has since left signs nobody out.
    pub(super) epoch: u64,
    /// Seconds left before another attempt, after one failed.
    cooldown: f32,
    /// It was dialled at a table, where only what the administration tells
    /// its players is taken from it: the lobby's own events wait until the
    /// player is back, and nothing is said of a socket that went.
    aside: bool,
    /// The versions the gateway named last ([`super::versions`]).
    pub(super) named: super::versions::Named,
}

/// One live listing socket.
struct Link {
    /// Held only to keep the socket open — the lobby feed never sends.
    _sender: crate::transport::WsSender,
    /// Incoming frames, drained without blocking.
    receiver: crate::transport::WsReceiver,
    /// Whether a listing has arrived on it. Until one has, this socket has
    /// not replaced the polling it exists to make unnecessary.
    delivered: bool,
    /// Natively the gateway's ping is heard every 20 seconds, even in an idle
    /// lobby.
    silence: Silence,
}

#[derive(Default)]
struct Silence(f32);

impl Silence {
    /// A clean TCP close raises an event immediately. A vanished route
    /// does not. Allow two missed pings and five seconds of scheduling
    /// slack before replacing a half-open connection. Where pings are not told of,
    /// an idle lobby is as silent as a dead line, and nothing is concluded.
    fn expired(&mut self, elapsed: f32, heard: bool, pings: bool) -> bool {
        self.0 = if heard { 0. } else { self.0 + elapsed };
        pings && self.0 >= 45.
    }
}

impl Feed {
    /// Whether the list is arriving by itself.
    pub(super) fn live(&self) -> bool {
        self.link
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .is_some_and(|l| l.delivered)
    }

    /// A subscription is waiting for its first matching listing.
    pub(super) fn loading(&self) -> bool {
        self.asked.is_some() && !self.live()
    }

    /// Closes the socket, whatever state it was in, and forgets any ticket
    /// still on its way.
    fn hang_up(&mut self) {
        self.set_link(None);
        self.asked = None;
        self.pending = None;
        self.dial = None;
    }

    fn set_link(&self, link: Option<Link>) {
        *self
            .link
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = link;
    }
}

/// Which session and page need a live subscription right now.
fn subscription(state: &LobbyState) -> Option<(u64, GameQuery)> {
    // Without an endpoint there is no subscription to wait for. In particular,
    // a failed relative ticket URL must not start the list's loading animation.
    if state.gateway.is_empty() {
        return None;
    }
    // Held on the table screen and in the deck builder: the socket is also
    // how the gateway knows this player is still here (`presence.rs`), and a
    // player who left a room to change decks has not left the room. The
    // sign-in screen has no token; a seated client has its seat's socket. A
    // session waiting on the terms buys no ticket: the gateway answers `403`
    // until they are accepted, which is no outage to warn the player of.
    match (state.lobby.token(), state.lobby.screen()) {
        (Some(_), Screen::Table | Screen::Build) if !state.terms.up() => {
            let query = if state.room_away {
                state.lobby.search_query()
            } else {
                state.lobby.query()
            };
            Some((state.lobby.session_serial(), query))
        }
        _ => None,
    }
}

/// The page the socket reads while its player sits at a table: the shortest
/// there is, for what the administration says stands in every one.
fn aside(state: &LobbyState) -> Option<(u64, GameQuery)> {
    let reads = !state.gateway.is_empty() && state.lobby.token().is_some() && !state.terms.up();
    let query = GameQuery {
        q: String::new(),
        offset: 0,
        limit: 1,
    };
    reads.then(|| (state.lobby.session_serial(), query))
}

/// Keeps the socket pointed at the page the player is reading, and posts what
/// arrives on it into the mailbox. At a table it keeps one for what the
/// administration has to say.
pub(super) fn feed(
    time: Res<Time<Real>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    mut feed: ResMut<Feed>,
) {
    let feed = &mut *feed;
    let at_table = phase.is_some_and(|phase| *phase.get() != crate::DuelPhase::Closed);
    let wanted = if at_table {
        aside(&state)
    } else {
        subscription(&state)
    };
    let Some(wanted) = wanted else {
        feed.hang_up();
        return;
    };
    if feed.aside != at_table {
        feed.hang_up();
        feed.aside = at_table;
        feed.cooldown = 0.;
    }
    if let Some((announcements, lines)) = read(&time, &state, &mailbox, feed, wanted)
        && state
            .bypass_change_detection()
            .lobby
            .hear(announcements, lines)
    {
        state.set_changed();
    }
}

/// What the administration tells its players, as a list carries it.
type Told = (
    Vec<client_core::manage::notices::Announcement>,
    Vec<client_core::manage::notices::TableLine>,
);

/// One frame of the socket. At a table it returns what the administration
/// says there.
fn read(
    time: &Time<Real>,
    state: &LobbyState,
    mailbox: &Mailbox,
    feed: &mut Feed,
    wanted: (u64, GameQuery),
) -> Option<Told> {
    if feed.epoch != state.gateway_epoch || feed.asked.as_ref() != Some(&wanted) {
        if feed.epoch != state.gateway_epoch {
            feed.cooldown = 0.;
        }
        feed.hang_up();
        if feed.cooldown > 0.0 {
            feed.cooldown -= time.delta_secs();
            return None;
        }
        let (dial, _) = TicketDial::start();
        feed.pending = Some(crate::net::request_ticket(
            &state.gateway,
            state.lobby.token().unwrap_or_default(),
            TicketSocket::Lobby,
        ));
        feed.dial = Some(dial);
        feed.epoch = state.gateway_epoch;
        feed.asked = Some(wanted);
        return None;
    }
    if let Some(answer) = feed
        .pending
        .as_ref()
        .and_then(crate::net::PendingTicket::take)
    {
        feed.pending = None;
        let step = feed
            .dial
            .as_mut()
            .map_or(Step::Wait, |d| d.answered(answer));
        perform(feed, state, mailbox, step);
        return None;
    }
    let mut lost = false;
    let mut retry = None;
    let mut told = None;
    {
        let mut held = feed
            .link
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let link = held.as_mut()?;
        let events = crate::transport::drain_socket(&link.receiver);
        let pings = crate::transport::HEARS_PINGS;
        if (link.silence).expired(time.delta_secs(), !events.is_empty(), pings) {
            lost = true;
        }
        for event in events {
            if !feed.aside {
                say_why_it_closed(&event, state, mailbox);
            }
            match event {
                ewebsock::WsEvent::Message(ewebsock::WsMessage::Text(text)) => {
                    // A frame we cannot read is not worth a red line across
                    // the lobby: the list on screen is still the list, and
                    // the next push is one chair away.
                    if let Ok(listing) =
                        serde_json::from_str::<baylee_client_core::lobby::GameListing>(&text)
                    {
                        link.delivered = true;
                        feed.named = super::versions::Named::of(&listing);
                        if feed.aside {
                            told = Some((listing.announcements, listing.lines));
                        } else {
                            post(mailbox, feed.epoch, LobbyEvent::Games(listing));
                        }
                    } else {
                        debug!("the lobby feed sent something unreadable");
                    }
                }
                ewebsock::WsEvent::Opened => {
                    if let Some(dial) = feed.dial.as_mut() {
                        dial.opened();
                    }
                }
                ewebsock::WsEvent::Error(_) | ewebsock::WsEvent::Closed => {
                    let step = feed.dial.as_mut().map_or(Step::GiveUp, TicketDial::failed);
                    if step == Step::FetchTicket {
                        retry = Some(step);
                    } else {
                        lost = true;
                    }
                    break;
                }
                ewebsock::WsEvent::Message(_) => {}
            }
        }
    }
    if let Some(step) = retry {
        perform(feed, state, mailbox, step);
    } else if lost {
        give_up(feed, state, mailbox);
    }
    told
}

/// A socket closed for a reason says it at once, in this client's words. What
/// follows is the same as for any other socket that went.
fn say_why_it_closed(event: &ewebsock::WsEvent, state: &LobbyState, mailbox: &Mailbox) {
    if let ewebsock::WsEvent::Error(text) = event
        && let Some(refusal) = client_core::refusal::of_socket_error(text)
    {
        let said = client_core::refusal::say(&refusal, state.lobby.lang());
        if client_core::refusal::ends_the_session(&refusal).is_some() {
            if let Ok(mut box_) = mailbox.0.lock() {
                let closed = Box::new(Reply::ClosedSaying(said));
                box_.push(Reply::Remote(state.gateway_epoch, closed));
            }
        } else {
            post(mailbox, state.gateway_epoch, LobbyEvent::Failed(said));
        }
    }
}

/// Does what the dial said to do next.
fn perform(feed: &mut Feed, state: &LobbyState, mailbox: &Mailbox, mut step: Step) {
    loop {
        match step {
            Step::Dial(ticket) => {
                let query = feed.asked.as_ref().map_or_default(|(_, q)| q.clone());
                match open(&feed_url(&state.gateway, &ticket, &query)) {
                    Ok(link) => {
                        feed.set_link(Some(link));
                        return;
                    }
                    Err(reason) => {
                        debug!(reason, "could not open the lobby feed");
                        step = feed.dial.as_mut().map_or(Step::GiveUp, TicketDial::failed);
                    }
                }
            }
            Step::FetchTicket => {
                // Refused before it opened: the ticket is spent or stale, and
                // a fresh one is one request away. Nobody is told.
                feed.set_link(None);
                if let Some(token) = state.lobby.token().filter(|_| feed.asked.is_some()) {
                    feed.pending = Some(crate::net::request_ticket(
                        &state.gateway,
                        token,
                        TicketSocket::Lobby,
                    ));
                }
                return;
            }
            // The gateway no longer knows the session: the player signs in
            // again, as after any other signed `401`.
            Step::Unauthorized => {
                let (epoch, aside) = (feed.epoch, feed.aside);
                feed.hang_up();
                feed.cooldown = REDIAL_SECS;
                if aside {
                    // Heard of when the player is back in the lobby.
                    feed.cooldown = ASIDE_SECS;
                } else if let Ok(mut box_) = mailbox.0.lock() {
                    box_.push(Reply::Remote(epoch, Box::new(Reply::Expired)));
                }
                return;
            }
            Step::GiveUp => {
                give_up(feed, state, mailbox);
                return;
            }
            Step::Wait => return,
        }
    }
}

/// The dial is over without a socket: wait, then try again, and say the
/// gateway is gone meanwhile.
pub(super) fn give_up(feed: &mut Feed, state: &LobbyState, mailbox: &Mailbox) {
    let epoch = feed.epoch;
    let aside = feed.aside;
    feed.hang_up();
    feed.cooldown = if aside { ASIDE_SECS } else { REDIAL_SECS };
    // Said at once rather than when the next poll times out; the next
    // listing, from either path, says it is back. A socket that named no
    // gateway lost none, and a session that has ended lost nothing: a gateway
    // closes the socket of the account it deletes, and this runs before
    // `poll`, so that close can stand behind the deletion's own answer.
    if !aside
        && state.gateway.contains("://")
        && let Ok(mut box_) = mailbox.0.lock()
    {
        box_.push(Reply::Remote(
            epoch,
            Box::new(Reply::Event(LobbyEvent::GatewayLost)),
        ));
    }
}

/// Leaves an event where [`super::poll`] will find it next frame.
fn post(mailbox: &Mailbox, epoch: u64, event: LobbyEvent) {
    if let Ok(mut box_) = mailbox.0.lock() {
        box_.push(Reply::Remote(epoch, Box::new(Reply::Event(event))));
    }
}

/// The feed's websocket URL for a ticket and the page it subscribes to. The
/// session is not in it (#294): only the ticket it bought.
pub(crate) fn feed_url(gateway: &str, ticket: &str, query: &GameQuery) -> String {
    format!(
        "{}{}",
        crate::net::ws_base(gateway),
        baylee_client_core::wsticket::lobby_socket_path(
            &super::http::escape(ticket),
            &super::http::params(query)
        )
    )
}

/// Opens the socket at `url`.
fn open(url: &str) -> Result<Link, String> {
    let (sender, receiver) = crate::transport::ws_connect(url, ewebsock::Options::default())?;
    Ok(Link {
        _sender: sender,
        receiver,
        delivered: false,
        silence: Silence::default(),
    })
}

/// The reconnecting strip's two halves (WP0b-3): says when a feed that was
/// live is down — written into the lobby's state only when it turns, so a
/// quiet feed rebuilds nothing — and dials at once on Retry now.
pub(super) fn follow_the_feed(
    mut feed: ResMut<Feed>,
    mut state: ResMut<LobbyState>,
    mut was_live: Local<bool>,
) {
    if state.retry_feed {
        state.retry_feed = false;
        feed.hang_up();
        feed.cooldown = 0.0;
    }
    let reading = state.lobby.token().is_some()
        && !state.lobby.offline()
        && matches!(state.lobby.screen(), Screen::Table | Screen::Build);
    let live = feed.live();
    if live || !reading {
        *was_live = live;
    }
    let down = reading && !live && *was_live && feed.cooldown > 0.0;
    if state.feed_down != down {
        state.feed_down = down;
    }
}

#[cfg(test)]
mod tests {
    use super::{Feed, LobbyEvent, LobbyState, Mailbox, feed};
    use bevy::prelude::{App, Real, Time, Update};

    #[test]
    fn a_quiet_lobby_survives_regular_pings_but_not_a_silent_half_open_socket() {
        let mut silence = super::Silence::default();
        for _ in 0..10 {
            assert!(!silence.expired(19., false, true));
            assert!(!silence.expired(1., true, true));
        }
        assert!(!silence.expired(44., false, true));
        // Frames queued during a stall are consumed before timing out.
        assert!(!silence.expired(80., true, true));
        assert!(silence.expired(45., false, true));
        // A browser says nothing of the pings that came meanwhile.
        assert!(!silence.expired(3600., false, false));
    }

    /// No socket address this client builds carries a secret (#294): the
    /// lobby's feed is handed a ticket, and neither a token nor the
    /// session is in its URL (the seat's socket is held to the same in `net`).
    #[test]
    fn feed_url_carries_no_token() {
        let url = super::feed_url(
            "https://play.example",
            "tkt",
            &baylee_client_core::lobby::GameQuery::default(),
        );
        assert!(url.contains("ticket=tkt"), "{url}");
        assert!(!url.contains("token="), "{url}");
        assert!(!url.contains("deadbeef"), "the seat token is in {url}");
        assert!(!url.contains("5e55105e55105e55"), "the session is in {url}");
    }

    #[test]
    fn no_gateway_starts_neither_a_subscription_nor_loading() {
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        state.gateway.clear();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "fixture-session".into(),
            username: None,
        });
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .init_resource::<Mailbox>()
            .init_resource::<Feed>()
            .insert_resource(state)
            .add_systems(Update, feed);
        app.update();
        let feed = app.world().resource::<Feed>();
        assert!(!feed.loading());
        assert!(feed.asked.is_none());
        assert!(feed.pending.is_none());
    }

    /// The gateway answers `403` until the terms are accepted, which is no
    /// outage: no ticket is bought while the sheet stands, and one is after.
    #[test]
    fn a_session_waiting_on_the_terms_buys_no_ticket() {
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        state.gateway = "http://127.0.0.1:9".into();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "fixture-session".into(),
            username: None,
        });
        let lang = state.lobby.lang();
        let _ = state.terms.ask(lang);
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .init_resource::<Mailbox>()
            .init_resource::<Feed>()
            .insert_resource(state)
            .add_systems(Update, feed);
        app.update();
        assert!(app.world().resource::<Feed>().asked.is_none());
        let closed = app
            .world_mut()
            .resource_mut::<LobbyState>()
            .terms
            .not_now(false);
        assert!(closed.is_some());
        app.update();
        assert!(app.world().resource::<Feed>().asked.is_some());
    }
}
