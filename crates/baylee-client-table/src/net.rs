//! A duel played over the wire.
//!
//! # Why this is a host and not a client
//!
//! The renderer already talks to a [`DuelHost`] rather than to a game: solo
//! play installs the local adapter, which starts the bundled engine on desktop.
//! Playing against a person changes exactly one thing — where the
//! envelopes come from — so this module is a second [`DuelHost`] and nothing
//! above it changes. Both hosts decode the same protobuf envelopes with the
//! same function, which is what makes solo play a real test of the wire
//! format instead of a shortcut around it.
//!
//! # One socket, two platforms
//!
//! [`crate::transport::ws_connect`] is a background thread speaking
//! tungstenite natively (under the build's certificate policy) and
//! `ewebsock` over the browser's own `WebSocket` on wasm, behind one
//! non-blocking API. That
//! matters here: [`DuelHost::poll`] runs once per frame and may never wait on
//! I/O, and the browser build has no threads to wait on anything with.
//!
//! # What this host does not do
//!
//! It does not log in, list games, or pick a deck. It is handed a
//! [`SeatTicket`] — a game id and the seat token the gateway issued for it —
//! and connects. Getting that ticket is the lobby's job, and the lobby is
//! HTTP (see [`crate::settings::gateway_url`]).

mod administrator;
mod clock;
mod heartbeat;
mod party;
#[cfg(not(target_arch = "wasm32"))]
pub mod replica;

use crate::host::{DuelHost, HostMessage, LinkState, SeatViews, host_message};
use baylee_client_core::administrator::{Told, Withheld};
use baylee_client_core::wsticket::{Socket as TicketSocket, Step, TicketAnswer, TicketDial};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::PlayerAction;
use baylee_protocol::v1::{self, Envelope};
use ewebsock::{WsEvent, WsMessage};
use prost::Message as _;
use std::sync::{Arc, Mutex, PoisonError};

/// The largest frame this client will accept.
///
/// Both servers cap what they send at the same figure. A client that accepted
/// more would only be agreeing to allocate whatever a broken — or hostile —
/// host decided to send it.
const MAX_FRAME_BYTES: usize = 4 << 20;

/// Everything the gateway hands a player when they take a seat.
///
/// The token is the whole of the authorisation: it names one seat of one game,
/// and the gateway compares it in constant time against a stored hash. A
/// client cannot act for another seat by editing this, because the seat comes
/// from the token rather than from anything the client says afterwards.
#[derive(Clone, PartialEq, Eq)]
pub struct SeatTicket {
    /// Gateway base URL, e.g. `http://127.0.0.1:28766`.
    pub gateway: String,
    /// The game this ticket is for.
    pub game_id: String,
    /// The seat the ticket is expected to open.
    ///
    /// Only a hint: the table says which chair this is, in the opening
    /// payload, and [`NetworkHost`] believes the table.
    pub seat: PlayerId,
    /// The seat token issued by `POST /lobby/games` or `.../join`; for a
    /// spectator, the account's session.
    pub seat_token: String,
    /// Whether this ticket watches rather than sits (`docs/protocol.md`
    /// §"Spectators"): `/games/{id}/watch`, bought with the session.
    pub watch: bool,
}

impl std::fmt::Debug for SeatTicket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SeatTicket")
            .field("game_id", &self.game_id)
            .field("seat", &self.seat)
            .field("seat_token", &"<redacted>")
            .field("watch", &self.watch)
            .finish_non_exhaustive()
    }
}

/// A gateway base URL as a websocket URL of the same host.
///
/// Every socket this client opens against the gateway goes through here, so a
/// lobby feed and a seat cannot disagree about what `https` means.
#[must_use]
pub fn ws_base(gateway: &str) -> String {
    let base = gateway.trim_end_matches('/');
    match base.split_once("://") {
        Some(("https", rest)) => format!("wss://{rest}"),
        Some(("http", rest)) => format!("ws://{rest}"),
        // Already a websocket URL, or something the socket will refuse on
        // its own. Passing it through beats guessing at it.
        _ => base.to_string(),
    }
}

impl SeatTicket {
    /// The websocket URL this seat opens with a socket ticket from
    /// [`request_ticket`] (#294), saying which protocol this client speaks
    /// (#271). The seat token itself never goes into an address.
    #[must_use]
    pub fn socket_url(&self, ticket: &str) -> String {
        let base = ws_base(&self.gateway);
        let path = if self.watch {
            baylee_protocol::watch_socket_path(&self.game_id, ticket)
        } else {
            baylee_protocol::seat_socket_path(&self.game_id, ticket)
        };
        format!("{base}{path}")
    }

    /// The ticket this launch was handed, if it was handed one.
    ///
    /// Natively that is the environment (`BAYLEE_GAME`, `BAYLEE_SEAT_TOKEN`,
    /// optionally `BAYLEE_SEAT`). A browser is handed none: its player comes
    /// in through the lobby. Without one the client opens there.
    #[must_use]
    pub fn discover() -> Option<Self> {
        let (game_id, seat_token, seat) = Self::handover()?;
        if game_id.is_empty() || seat_token.is_empty() {
            return None;
        }
        Some(Self {
            gateway: crate::settings::gateway_url(),
            game_id,
            seat: PlayerId::new(seat),
            seat_token,
            watch: false,
        })
    }

    /// The platform's way of naming a game and a seat token.
    #[cfg(not(target_arch = "wasm32"))]
    fn handover() -> Option<(String, String, u8)> {
        // Same order as the gateway address: the environment first, then the
        // working directory's `.env`. Pasting a ticket into a file beats
        // re-exporting two variables in every shell.
        let value = |key: &str| {
            std::env::var(key)
                .ok()
                .filter(|v| !v.is_empty())
                .or_else(|| crate::settings::dotenv_value(key))
        };
        let game_id = value("BAYLEE_GAME")?;
        let seat_token = value("BAYLEE_SEAT_TOKEN")?;
        let seat = value("BAYLEE_SEAT")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        Some((game_id, seat_token, seat))
    }

    /// A page is handed none: a token in an address stays in the browser's
    /// history, and anyone could hand a player a link that seats them.
    #[cfg(target_arch = "wasm32")]
    const fn handover() -> Option<(String, String, u8)> {
        None
    }
}

/// The socket half that sends, in whatever form this platform has one.
///
/// A Bevy resource must be `Send + Sync`, and the browser's `WebSocket` handle
/// is neither — it belongs to the thread that created it. `SendWrapper` says
/// exactly that and checks it: touching it from another thread panics rather
/// than corrupting anything, and on wasm there is no other thread to touch it
/// from. Natively the sender is already a channel, so nothing is wrapped.
#[cfg(not(target_arch = "wasm32"))]
pub type SocketSender = crate::transport::WsSender;
/// See the native definition above.
#[cfg(target_arch = "wasm32")]
pub type SocketSender = send_wrapper::SendWrapper<ewebsock::WsSender>;

/// Wraps a fresh sender for this platform.
#[cfg(not(target_arch = "wasm32"))]
pub fn wrap_sender(sender: crate::transport::WsSender) -> SocketSender {
    sender
}

/// See the native definition above.
#[cfg(target_arch = "wasm32")]
pub fn wrap_sender(sender: crate::transport::WsSender) -> SocketSender {
    send_wrapper::SendWrapper::new(sender)
}

/// A socket-ticket request under way (#294): the answer lands here from
/// whatever thread (or browser callback) the request finished on, and the
/// frame loop picks it up with [`PendingTicket::take`]. Dropping it forgets
/// the request; a late answer then lands nowhere.
pub struct PendingTicket(Arc<Mutex<Option<TicketAnswer>>>);

impl PendingTicket {
    /// A ticket somebody else buys, and where they put the answer.
    pub fn promised() -> (Self, impl FnOnce(TicketAnswer) + Send + 'static) {
        let slot = Arc::new(Mutex::new(None));
        let landed = Arc::clone(&slot);
        let give = move |answer| {
            *landed.lock().unwrap_or_else(PoisonError::into_inner) = Some(answer);
        };
        (Self(slot), give)
    }

    /// The answer, once it has come.
    pub fn take(&self) -> Option<TicketAnswer> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

/// Asks `gateway` for a ticket to open `socket` with, proving it with
/// `bearer` in `Authorization` — the session for the lobby feed, the seat
/// token for a seat. A header, never the address: this is the one request
/// that still carries the long-lived secret, and it is an ordinary one.
pub fn request_ticket(gateway: &str, bearer: &str, socket: TicketSocket) -> PendingTicket {
    let (pending, give) = PendingTicket::promised();
    let url = format!(
        "{}{}",
        gateway.trim_end_matches('/'),
        baylee_protocol::WS_TICKET_PATH
    );
    let mut request = ehttp::Request::post(url, socket.request_body().into_bytes());
    request.headers = ehttp::Headers::new(&[
        ("Accept", "application/json"),
        ("Content-Type", "application/json"),
    ]);
    request
        .headers
        .insert("Authorization", format!("Bearer {bearer}"));
    crate::transport::fetch(request, move |result| {
        give(match result {
            Ok(response) => TicketAnswer::read(response.status, &response.bytes),
            Err(err) => TicketAnswer::Failed(err),
        });
    });
    pending
}

/// Buys the ticket of each dial of a socket that neither a seat token nor the
/// session opens (a game followed unseen, `docs/client-lobby.md`
/// §"Administration"). Asked once per dial, on the frame loop, so it answers
/// later.
pub type Tickets = Arc<dyn Fn() -> PendingTicket + Send + Sync>;

/// A game an administrator follows without anybody at the table being told
/// (`docs/client-lobby.md` §"Administration"), while its table stands.
pub struct Unseen {
    /// Which game.
    pub game: String,
    /// Who buys its sockets' tickets.
    pub tickets: Tickets,
    /// Why this game shows them what a spectator sees and no more; `None` where
    /// it shows them everything (`docs/protocol.md` §"What the administrator
    /// sees").
    pub withheld: Option<Withheld>,
}

/// One live connection.
struct Link {
    /// Outgoing frames.
    sender: Sender,
    /// Incoming events, drained without blocking.
    receiver: crate::transport::WsReceiver,
}

/// Where a seat's frames go: to a gateway, or to a party on this network.
enum Sender {
    Socket(SocketSender),
    Party(baylee_party_client::SeatLine),
}

impl Sender {
    /// Without waiting. `false`: this connection is over. A socket says so itself.
    fn send(&mut self, frame: Vec<u8>) -> bool {
        match self {
            Self::Socket(socket) => {
                socket.send(WsMessage::Binary(frame));
                true
            }
            Self::Party(line) => line.send(frame),
        }
    }
}

/// Opens a seat's socket at `url`.
fn open_socket(url: String) -> Result<Link, String> {
    let options = ewebsock::Options {
        max_incoming_frame_size: MAX_FRAME_BYTES,
        ..ewebsock::Options::default()
    };
    let (sender, receiver) = crate::transport::ws_connect(url, options)?;
    Ok(Link {
        sender: Sender::Socket(wrap_sender(sender)),
        receiver,
    })
}

/// Transport state independent of protocol decoding, so an Error cannot leave
/// the UI waiting forever for a Closed event the platform may never send.
#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // Open socket, interrupted session, and redial in flight.
struct Connection {
    open: bool,
    lost: bool,
    dialling: bool,
}

impl Connection {
    fn observe(&mut self, event: &WsEvent) {
        match event {
            WsEvent::Opened => {
                self.open = true;
                // A replacement socket can carry a handshake immediately.
                // Only a freshly decoded view can reopen the old board.
                self.dialling = self.lost;
            }
            WsEvent::Error(_) | WsEvent::Closed => {
                self.open = false;
                self.lost = true;
                self.dialling = false;
            }
            WsEvent::Message(_) => {}
        }
    }
}

/// A duel hosted somewhere else.
///
/// Holds no game state of its own: the table is authoritative about every
/// part of it, including which seat this client is sitting in.
pub struct NetworkHost {
    #[cfg(not(target_arch = "wasm32"))]
    protected: Option<replica::Binding>,
    #[cfg(not(target_arch = "wasm32"))]
    relay_ticket: Option<zeroize::Zeroizing<String>>,
    /// How to reach the table, and how to prove which chair this is.
    ticket: SeatTicket,
    /// Who buys the socket's tickets, where that is not the ticket's bearer.
    tickets: Option<Tickets>,
    /// The hidden cards of a game followed unseen; no other table has any.
    follows: Option<administrator::Follows>,
    /// The table's way to a party on this network, which needs no ticket.
    party: Option<party::Party>,
    /// The socket, once a ticket has been had for it (#294).
    ///
    /// Behind a `Mutex` only to be `Sync`, which a Bevy resource must be; the
    /// host is never actually shared, so every access is `get_mut` and no lock
    /// is ever taken.
    link: Mutex<Option<Link>>,
    /// The ticket request of the dial under way, if one is waiting.
    pending: Option<PendingTicket>,
    /// Where this dial stands: fetching a ticket, opening the socket, open.
    dial: TicketDial,
    /// The seat, as last confirmed by the table.
    seat: PlayerId,
    /// An eliminated player's current stream stays open for the rest of the
    /// game. It still belongs to this seat, but cannot take input or be renewed.
    eliminated: bool,
    /// Highest sequence number seen, so a reconnect can ask for the rest.
    last_seq: u64,
    connection: Connection,
    heartbeat: heartbeat::Heartbeat,
    /// Frames waiting for the socket to open.
    ///
    /// A browser `WebSocket` throws on a send before `onopen`, and the first
    /// thing a reconnect wants to send is precisely the message that arrives
    /// before then.
    outbox: Vec<Envelope>,
    /// Messages this host produced itself, rather than received.
    pending_out: Vec<HostMessage>,
    /// What this seat's frames left it.
    views: SeatViews,
    /// The protocol of a table that refused this client's (#271).
    ///
    /// Set in the same [`DuelHost::poll`] that drains the refusal and the
    /// close behind it, and never cleared, so [`DuelHost::link`] never shows
    /// the retry schedule a closed socket it could redial.
    refused: Option<u32>,
    /// What the player reads for a socket the gateway closed for good.
    closed: Option<baylee_client_core::i18n::Phrase>,
    /// Dials since the socket was last open whose ticket the gateway
    /// refused (`401`): the seat token no longer admits this client. Read by
    /// the reconnect schedule for what it says when it runs out
    /// (`reconnect::gave_up`).
    ticket_refusals: u32,
    clock: clock::Clock,
    clock_origin: web_time::Instant,
    next_probe: u64,
    pending_ready: bool,
    clock_open: bool,
}

impl NetworkHost {
    /// Connects to the table named by a ticket.
    ///
    /// Returns as soon as the socket's ticket has been asked for — nothing
    /// here waits for an answer or a handshake, because a frame is the only
    /// place this client is allowed to wait. The socket is opened by
    /// [`DuelHost::poll`] once the ticket has come (#294), and the first
    /// messages arrive there too.
    ///
    /// # Errors
    /// Never, today: a socket that cannot be created is a failed dial, which
    /// the link reports. Kept a `Result` for the callers that already handle
    /// one.
    pub fn connect(ticket: SeatTicket) -> Result<Self, String> {
        let mut host = Self::new(ticket, None);
        host.fetch_ticket();
        Ok(host)
    }

    /// Follows the table named by a ticket that watches, its sockets' tickets
    /// bought by `tickets`; the ticket's own bearer is never used. Its sockets
    /// are asked for the hidden cards as well unless they are `withheld`.
    #[must_use]
    pub fn followed(ticket: SeatTicket, tickets: Tickets, withheld: Option<Withheld>) -> Self {
        let mut host = Self::new(
            SeatTicket {
                watch: true,
                seat_token: String::new(),
                ..ticket
            },
            None,
        );
        host.tickets = Some(tickets);
        host.follows = Some(administrator::Follows::new(withheld));
        host.fetch_ticket();
        host
    }

    /// The address of this table's next socket.
    fn dial_url(&self, ticket: &str) -> String {
        if self
            .follows
            .as_ref()
            .is_some_and(administrator::Follows::everything)
        {
            let path = baylee_protocol::administrator_socket_path(&self.ticket.game_id, ticket);
            return format!("{}{path}", ws_base(&self.ticket.gateway));
        }
        self.ticket.socket_url(ticket)
    }

    fn new(ticket: SeatTicket, pending: Option<PendingTicket>) -> Self {
        let (dial, _) = TicketDial::start();
        let watch = ticket.watch;
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            protected: None,
            #[cfg(not(target_arch = "wasm32"))]
            relay_ticket: None,
            seat: ticket.seat,
            eliminated: false,
            ticket,
            tickets: None,
            follows: None,
            party: None,
            link: Mutex::new(None),
            pending,
            dial,
            last_seq: 0,
            connection: Connection::default(),
            heartbeat: heartbeat::Heartbeat::default(),
            // A spectator says nothing to the table, not even who it is.
            outbox: if watch {
                Vec::new()
            } else {
                vec![a_person_answers()]
            },
            pending_out: Vec::new(),
            views: SeatViews::default(),
            refused: None,
            closed: None,
            ticket_refusals: 0,
            clock: clock::Clock::default(),
            clock_origin: web_time::Instant::now(),
            next_probe: 0,
            pending_ready: false,
            clock_open: !watch,
        }
    }

    /// Opens the ranked relay's socket for `ticket`, with the `binding` that tells the table when the seat is attached.
    ///
    /// # Errors
    ///
    /// Errs when the ticket's gateway gives no socket address, its seat token is not 64 lowercase hex digits, or the socket cannot be opened.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ranked(mut ticket: SeatTicket, binding: replica::Binding) -> Result<Self, String> {
        let endpoint = replica::socket_url(&ticket.gateway)?;
        let secret = zeroize::Zeroizing::new(std::mem::take(&mut ticket.seat_token));
        if secret.len() != 64
            || !secret
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        {
            return Err("invalid ranked relay ticket".to_owned());
        }
        let mut host = Self::new(ticket, None);
        host.link = Mutex::new(Some(open_socket(endpoint)?));
        host.protected = Some(binding);
        host.relay_ticket = Some(secret);
        Ok(host)
    }

    /// Re-dials, and asks the table for whatever this seat missed.
    ///
    /// The gateway answers a `ResumeGame` with a full snapshot when the client
    /// is behind and with nothing at all when it is not, so calling this after
    /// a hiccup costs one round trip and never re-renders a table that never
    /// moved. Deliberately not automatic: only the application knows whether a
    /// player is still sitting there, and a host that redialled by itself
    /// would hammer a gateway that is down.
    ///
    /// Every redial asks for a fresh socket ticket first (#294): the last
    /// one was spent on the socket that just went away.
    ///
    /// # Errors
    /// An eliminated seat no longer has a capability to reconnect.
    pub fn redial(&mut self) -> Result<(), String> {
        if self.eliminated {
            return Err("an eliminated seat cannot reconnect".to_owned());
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(binding) = &self.protected {
            binding.lost();
            return Ok(());
        }
        *self.link.get_mut().unwrap_or_else(PoisonError::into_inner) = None;
        let (dial, _) = TicketDial::start();
        self.dial = dial;
        match &self.party {
            Some(party) => self.link = Mutex::new(Some(party.connect())),
            None => self.fetch_ticket(),
        }
        self.connection.open = false;
        self.clock = clock::Clock::default();
        self.next_probe = 0;
        self.pending_ready = false;
        self.clock_open = !self.ticket.watch;
        // Every attachment brings a fresh base, even at the same sequence.
        self.views = SeatViews::default();
        if let Some(follows) = &mut self.follows {
            follows.dialled();
        }
        self.connection.lost = true;
        self.connection.dialling = true;
        self.prepare_resume();
        Ok(())
    }

    fn prepare_resume(&mut self) {
        // The socket might have died before its handshake went out. Preserve
        // only the strongest requested resync, never an old move, one-shot
        // hand share, readiness acknowledgement or clock probe.
        let last_seq = self.outbox.drain(..).fold(self.last_seq, |seq, frame| {
            if let Some(v1::envelope::Msg::Resume(resume)) = frame.msg {
                seq.min(resume.last_seq)
            } else {
                seq
            }
        });
        // A spectator's socket is sent the whole table as it opens, and has
        // nothing to say to it.
        if self.ticket.watch {
            return;
        }
        let resume = Envelope {
            msg: Some(v1::envelope::Msg::Resume(v1::ResumeGame {
                game_id: self.ticket.game_id.clone(),
                seat_token: self.ticket.seat_token.clone(),
                last_seq,
            })),
        };
        self.outbox.extend([resume, a_person_answers()]);
    }

    /// Asks for a ticket for this seat's socket.
    fn fetch_ticket(&mut self) {
        self.pending = Some(match &self.tickets {
            Some(buy) => buy(),
            None => request_ticket(
                &self.ticket.gateway,
                &self.ticket.seat_token,
                ticket_socket(&self.ticket),
            ),
        });
    }

    /// Picks up the ticket request's answer, if it has come, and acts on it.
    fn collect_ticket(&mut self) {
        let Some(answer) = self.pending.as_ref().and_then(PendingTicket::take) else {
            return;
        };
        self.pending = None;
        let step = self.dial.answered(answer);
        self.perform(step);
    }

    /// Does what the dial said to do next.
    fn perform(&mut self, mut step: Step) {
        #[cfg(not(target_arch = "wasm32"))]
        if self.protected.is_some() {
            return;
        }
        loop {
            match step {
                Step::Dial(ticket) => match open_socket(self.dial_url(&ticket)) {
                    Ok(link) => {
                        *self.link.get_mut().unwrap_or_else(PoisonError::into_inner) = Some(link);
                        return;
                    }
                    Err(reason) => {
                        bevy::log::warn!(reason, "could not open the seat socket");
                        step = self.dial.failed();
                    }
                },
                Step::FetchTicket => {
                    *self.link.get_mut().unwrap_or_else(PoisonError::into_inner) = None;
                    self.fetch_ticket();
                    return;
                }
                // A seat token the gateway no longer takes is a chair that is
                // not this client's any more, or a check the gateway could
                // not make (it answers a failed Central check `401` too); to
                // the player it is the same link that will not come back as
                // a refused upgrade was before #294, and the reconnect
                // schedule dials on. Counted, and said in the log, so that
                // the schedule can tell a sign-in that ended from an outage
                // when it runs out, and a report can show which it was.
                Step::Unauthorized => {
                    self.ticket_refusals = self.ticket_refusals.saturating_add(1);
                    self.no_hidden_cards();
                    bevy::log::warn!(
                        refusals = self.ticket_refusals,
                        "the gateway refused this seat's socket ticket (401)"
                    );
                    self.connection.observe(&WsEvent::Error("no socket".into()));
                    return;
                }
                Step::GiveUp => {
                    self.connection.observe(&WsEvent::Error("no socket".into()));
                    return;
                }
                Step::Wait => return,
            }
        }
    }

    /// Whether the socket has opened and not since closed.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.connection.open
    }

    /// The last sequence number this client has seen.
    #[must_use]
    pub const fn last_seq(&self) -> u64 {
        self.last_seq
    }

    /// Asks the table for a whole view when a frame could not be placed.
    ///
    /// Having seen nothing is what gets one, whatever the table thinks this
    /// seat holds. A spectator has nothing to say to a table, and the gateway
    /// only catches up a socket it knows has fallen behind, so it dials again:
    /// a watching socket is sent the whole table as it opens.
    fn ask_for_a_whole_view(&mut self) {
        if !self.views.take_lost() {
            return;
        }
        if self.eliminated {
            // Neither a resume nor a new seat ticket is allowed. Stop
            // rather than leave a frozen board looking like a live table.
            self.suspend();
            return;
        }
        if self.ticket.watch {
            let _ = self.redial();
            return;
        }
        let resume = Envelope {
            msg: Some(v1::envelope::Msg::Resume(v1::ResumeGame {
                game_id: self.ticket.game_id.clone(),
                seat_token: self.ticket.seat_token.clone(),
                last_seq: 0,
            })),
        };
        self.outbox.insert(0, resume);
    }

    /// Remembers how far along the game this client is.
    ///
    /// Both a view and a choice carry the number, and a seat can be sent
    /// either one last, so both are counted.
    fn note_seq(&mut self, envelope: &Envelope) {
        let seq = match &envelope.msg {
            Some(v1::envelope::Msg::StateDelta(delta)) => delta.seq,
            Some(v1::envelope::Msg::ChoiceRequest(request)) => request.seq,
            _ => return,
        };
        self.last_seq = self.last_seq.max(seq);
    }

    /// Remembers a table that refused this client's protocol (#271).
    ///
    /// The gateway's sentence names both numbers and goes to the log; the
    /// player is told which side is behind, from [`LinkState::Refused`].
    fn note_refusal(&mut self, envelope: &Envelope) {
        if let Some(v1::envelope::Msg::HelloAck(ack)) = &envelope.msg
            && !ack.compatible
        {
            // The number and not its sentence: the gateway wrote that.
            bevy::log::warn!(table = ack.protocol_version, "refused by the table");
            self.refused = Some(ack.protocol_version);
        }
    }

    /// Remembers a seat the gateway closed for good, saying why.
    fn note_closing(&mut self, event: &WsEvent) {
        if let WsEvent::Error(text) = event
            && let Some(refusal) = baylee_client_core::refusal::of_socket_error(text)
            && let Some(said) = baylee_client_core::refusal::ends_the_session(&refusal)
        {
            bevy::log::warn!(code = refusal.code, "the gateway closed this seat");
            self.closed = Some(said);
            self.no_hidden_cards();
        }
    }

    /// Takes the hidden cards of a followed table off it.
    fn no_hidden_cards(&mut self) {
        if let Some(follows) = &mut self.follows {
            follows.over();
        }
    }

    /// Sends everything that was waiting for the socket to open.
    /// False discards the rest of a socket batch after a seat binding mismatch.
    fn receive(&mut self, envelope: Envelope, out: &mut Vec<HostMessage>) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.protected.as_ref().is_some_and(|b| !b.current()) {
            return true;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let (envelope, stamp) = if let Some(binding) = &self.protected
            && binding.mirrored
        {
            let Some(projection) = binding.decode(envelope) else {
                return true;
            };
            projection
        } else {
            (envelope, None)
        };
        if let (Some(follows), Some(v1::envelope::Msg::AdministratorTable(table))) =
            (&mut self.follows, &envelope.msg)
        {
            if !follows.read(table) {
                let _ = self.redial();
            }
            return true;
        }
        let now = self.clock_origin.elapsed().as_millis() as u64;
        match &envelope.msg {
            Some(v1::envelope::Msg::Curtain(_)) => self.clock_open = false,
            Some(v1::envelope::Msg::ClockProbe(probe)) => {
                let calibrated = self.clock.ready();
                self.clock
                    .sample(probe.client_time_ms, now, probe.server_time_ms);
                if !calibrated && self.clock.ready() {
                    bevy::log::debug!("table clock synchronized");
                }
            }
            Some(v1::envelope::Msg::TableLoading(status)) => {
                out.push(HostMessage::Preparing {
                    ready: status.ready,
                    total: status.total,
                    starts_in: (status.enter_at_ms != 0)
                        .then(|| self.clock.until(now, status.enter_at_ms))
                        .flatten(),
                });
            }
            _ => {}
        }
        self.note_seq(&envelope);
        self.note_refusal(&envelope);
        if !crate::host::try_merge_log_chunk(out, &envelope)
            && let Some(message) = host_message(envelope, &mut self.views)
        {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(binding) = &self.protected
                && match &message {
                    HostMessage::Static(s) => s.your_seat != self.ticket.seat,
                    HostMessage::View(v, _) => v.seat != self.ticket.seat,
                    _ => false,
                }
            {
                binding.lost();
                out.clear();
                return false;
            }
            #[cfg(not(target_arch = "wasm32"))]
            if let (Some(binding), Some(head)) = (&mut self.protected, stamp) {
                binding.rendered(head, &message);
            }
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(binding) = &mut self.protected
                && !binding.mirrored
                && matches!(&message, HostMessage::View(..))
            {
                binding.single_snapshot();
            }
            if let HostMessage::Static(statics) = &message {
                // The table decides which chair this is; a
                // ticket could only ever guess at it.
                self.seat = statics.your_seat;
            }
            if let HostMessage::View(view, _) = &message
                && self.connection.open
            {
                self.heartbeat.view(now);
                self.connection.lost = false;
                self.connection.dialling = false;
                if !self.read_only()
                    // A party takes no account away: whoever lost keeps their seat.
                    && self.party.is_none()
                    && view.seats.len() > 2
                    && view.seat == self.seat
                    && view
                        .seat(self.seat)
                        .is_some_and(baylee_view::SeatView::has_lost)
                {
                    // The gateway releases the account immediately. Keep
                    // receiving the same filtered views, without even a
                    // clock probe or a queued action from before the loss.
                    self.eliminated = true;
                    self.outbox.clear();
                    self.pending_ready = false;
                    self.clock_open = false;
                }
            }
            out.push(message);
        }
        self.ask_for_a_whole_view();
        true
    }

    fn read_only(&self) -> bool {
        self.ticket.watch || self.eliminated
    }

    fn send_input(&mut self, envelope: Envelope) {
        if !self.connection.open || self.connection.lost {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(binding) = &self.protected {
            if binding.hold().is_some() {
                return;
            }
            if binding.mirrored {
                binding.enqueue(&envelope);
                return;
            }
        }
        self.outbox.push(envelope);
        self.flush();
    }

    fn flush(&mut self) {
        if !self.connection.open || self.outbox.is_empty() {
            return;
        }
        let Some(link) = self
            .link
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
        else {
            return;
        };
        let sent = self
            .outbox
            .drain(..)
            .all(|envelope| link.sender.send(envelope.encode_to_vec()));
        if !sent {
            self.suspend();
        }
    }
}

/// Which socket a ticket buys: a seat's, or a spectator's.
fn ticket_socket(ticket: &SeatTicket) -> TicketSocket<'_> {
    if ticket.watch {
        TicketSocket::Watch {
            game_id: &ticket.game_id,
        }
    } else {
        TicketSocket::Seat {
            game_id: &ticket.game_id,
        }
    }
}

/// What answers this seat, for the game's record (#315): a person. The
/// first thing every socket sends, before its ready and any answer
/// (`docs/protocol.md` §"Who answers a seat, as it says"); the table shows
/// it to nobody.
fn a_person_answers() -> Envelope {
    Envelope {
        msg: Some(v1::envelope::Msg::SeatMind(v1::SeatMind {
            kind: v1::seat_mind::Kind::Human as i32,
            ..v1::SeatMind::default()
        })),
    }
}

impl DuelHost for NetworkHost {
    #[cfg(not(target_arch = "wasm32"))]
    fn take_ranked_clocks(&mut self, new_view: bool) -> Option<crate::host::RankedClocks> {
        self.protected.as_mut()?.clocks(new_view)
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn ranked_cursor(&self) -> Option<(u64, u64, [u8; 32])> {
        self.protected.as_ref()?.cursor()
    }

    fn poll(&mut self) -> Vec<HostMessage> {
        let mut out = std::mem::take(&mut self.pending_out);
        self.collect_ticket();
        let events: Vec<WsEvent> = match self
            .link
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
        {
            Some(link) => crate::transport::drain_socket(&link.receiver),
            None => Vec::new(),
        };
        for event in events {
            self.note_closing(&event);
            match &event {
                WsEvent::Opened => {
                    self.heartbeat
                        .opened(self.clock_origin.elapsed().as_millis() as u64);
                    #[cfg(not(target_arch = "wasm32"))]
                    if let Some(secret) = self.relay_ticket.take()
                        && let Some(link) = self
                            .link
                            .get_mut()
                            .unwrap_or_else(PoisonError::into_inner)
                            .as_mut()
                    {
                        link.sender.send(secret.as_bytes().to_vec());
                    }
                    self.dial.opened();
                    self.ticket_refusals = 0;
                }
                WsEvent::Error(_) | WsEvent::Closed if self.party.is_some() => {
                    if self.party.as_ref().is_some_and(party::Party::is_gone) {
                        self.closed = Some(baylee_client_core::Phrase::LinkGaveUp);
                    }
                }
                WsEvent::Error(_) | WsEvent::Closed if self.dial.in_flight() => {
                    // Refused before it opened: most likely a ticket that
                    // expired or was spent. A fresh one, silently, while the
                    // retries last (#294); the rest of this socket's events
                    // belong to a dial that is over.
                    let step = self.dial.failed();
                    if step == Step::FetchTicket {
                        self.perform(step);
                        break;
                    }
                }
                WsEvent::Error(_) | WsEvent::Closed => {
                    let _ = self.dial.failed();
                }
                WsEvent::Message(_) => {
                    self.heartbeat
                        .heard(self.clock_origin.elapsed().as_millis() as u64);
                }
            }
            self.connection.observe(&event);
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(binding) = &self.protected {
                binding.connection(self.connection.open);
            }
            #[cfg(not(target_arch = "wasm32"))]
            if self.connection.lost
                && !self.connection.dialling
                && let Some(binding) = &self.protected
            {
                binding.lost();
            }
            match event {
                WsEvent::Message(WsMessage::Binary(bytes)) => {
                    match Envelope::decode(bytes.as_slice()) {
                        Ok(envelope) => {
                            if !self.receive(envelope, &mut out) {
                                break;
                            }
                        }
                        Err(e) => out.push(HostMessage::Failed(format!("unreadable frame: {e}"))),
                    }
                }
                // The protocol is binary throughout; text on this socket is
                // somebody else's, and pings answer themselves.
                // All transport failures drive the reconnect state, including
                // errors without a subsequent Closed event on the first dial.
                WsEvent::Message(_) | WsEvent::Opened | WsEvent::Error(_) | WsEvent::Closed => {}
            }
        }
        self.check_transport();
        if self.pending_ready && self.clock.ready() {
            bevy::log::debug!(seat = self.seat.get(), "sending table readiness");
            self.pending_ready = false;
            self.outbox.push(Envelope {
                msg: Some(v1::envelope::Msg::SeatReady(v1::SeatReady {})),
            });
        }
        self.flush();
        out
    }

    fn submit(&mut self, action: PlayerAction) {
        if self.read_only() {
            return;
        }
        let envelope = Envelope {
            msg: Some(v1::envelope::Msg::PlayerAction(v1::PlayerActionMsg {
                game_id: self.ticket.game_id.clone(),
                // The socket is already bound to one seat of one game. Sending
                // the token again in every frame would spread it further
                // without proving anything the connection has not proved.
                seat_token: String::new(),
                action: baylee_core::wire::encode(&action),
            })),
        };
        self.send_input(envelope);
    }

    fn seat_setting(&mut self, setting: baylee_view::SeatSetting) {
        if self.read_only() {
            return;
        }
        self.send_input(Envelope {
            msg: Some(v1::envelope::Msg::SeatSetting(v1::SeatSettingMsg {
                setting: baylee_core::wire::encode(&setting),
            })),
        });
    }

    fn ready(&mut self) {
        self.pending_ready = !self.read_only();
        bevy::log::debug!(seat = self.seat.get(), "opening table prepared");
    }

    fn seat(&self) -> PlayerId {
        self.seat
    }

    fn watching(&self) -> bool {
        self.ticket.watch
    }

    fn at_a_party(&self) -> bool {
        self.party.is_some()
    }

    fn seat_token(&self) -> Option<&str> {
        Some(self.ticket.seat_token.as_str()).filter(|token| !token.is_empty())
    }

    fn link(&self) -> LinkState {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(binding) = &self.protected {
            if self.connection.lost && !self.connection.dialling
                || self.closed.is_some()
                || self.refused.is_some()
            {
                binding.lost();
            }
            if let Some(phrase) = binding.hold() {
                return LinkState::RankedHold(phrase);
            }
            if self.connection.lost || self.closed.is_some() || self.refused.is_some() {
                binding.lost();
                return LinkState::RankedHold(baylee_client_core::Phrase::RankedHostHold);
            }
        }
        if let Some(table) = self.refused {
            return LinkState::Refused { table };
        }
        if let Some(said) = self.closed {
            return LinkState::Closed(said);
        }
        if self.eliminated && self.connection.lost {
            return LinkState::Closed(baylee_client_core::Phrase::WorldWatchUnavailable);
        }
        match (self.connection.lost, self.connection.dialling) {
            (false, _) => LinkState::Up,
            (true, true) => LinkState::Connecting,
            (true, false) => LinkState::Down,
        }
    }

    fn late_ms(&self) -> u64 {
        // A line that is down is not a crowded one, and is dialled again.
        if !self.connection.open || self.read_only() {
            return 0;
        }
        self.clock
            .late(self.clock_origin.elapsed().as_millis() as u64)
    }

    fn measure(&mut self, on: bool) {
        if self.heartbeat.measuring && !on {
            self.clock.silent();
        }
        self.heartbeat.measuring = on;
    }

    fn ticket_refusals(&self) -> u32 {
        self.ticket_refusals
    }

    fn suspend(&mut self) {
        *self.link.get_mut().unwrap_or_else(PoisonError::into_inner) = None;
        self.pending = None;
        self.pending_ready = false;
        self.outbox.clear();
        self.connection.observe(&WsEvent::Closed);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(binding) = &self.protected {
            // Only the account worker may replace a protected socket.
            // Its certified proposal journal survives the transport.
            self.relay_ticket = None;
            binding.lost();
        }
    }

    fn close(&mut self, said: baylee_client_core::Phrase) {
        self.suspend();
        self.closed = Some(said);
        self.no_hidden_cards();
    }

    fn take_hidden_cards(&mut self) -> Option<Told> {
        self.follows.as_mut()?.take()
    }

    fn reconnect(&mut self) -> Result<(), String> {
        if self.refused.is_some() {
            return Err("this table refused this client's protocol".to_string());
        }
        if self.closed.is_some() {
            return Err("the gateway closed this seat for good".to_string());
        }
        self.redial()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_redial_rebuilds_only_its_handshake_never_a_move_or_a_hand_share() {
        let resume = |last_seq| Envelope {
            msg: Some(v1::envelope::Msg::Resume(v1::ResumeGame {
                last_seq,
                ..Default::default()
            })),
        };
        let action = Envelope {
            msg: Some(v1::envelope::Msg::PlayerAction(v1::PlayerActionMsg {
                action: vec![1, 2, 3],
                ..Default::default()
            })),
        };
        let mut host = NetworkHost::new(ticket("https://gateway.example"), None);
        host.last_seq = 8;
        host.outbox.extend([
            resume(5),
            action.clone(),
            resume(0),
            Envelope {
                msg: Some(v1::envelope::Msg::SeatSetting(v1::SeatSettingMsg::default())),
            },
        ]);
        host.prepare_resume();
        host.prepare_resume();
        host.send_input(action);
        assert_eq!(host.outbox.len(), 2);
        assert!(
            matches!(&host.outbox[0].msg, Some(v1::envelope::Msg::Resume(r)) if r.last_seq == 0)
        );
        assert_eq!(host.outbox[1], a_person_answers());
    }

    #[test]
    fn errors_without_closed_trigger_reconnection_on_every_dial() {
        for (open, dialling) in [(false, false), (true, false), (false, true)] {
            let mut connection = Connection {
                open,
                dialling,
                lost: dialling,
            };
            connection.observe(&WsEvent::Error("socket failed".into()));
            assert!(!connection.open);
            assert!(connection.lost);
            assert!(!connection.dialling);
            connection.observe(&WsEvent::Opened);
            assert!(connection.open);
            assert!(connection.lost && connection.dialling);
        }
    }

    #[test]
    fn suspension_keeps_the_seat_but_input_requires_a_decoded_replacement_view() {
        let mut host = NetworkHost::new(ticket("https://gateway.example"), None);
        host.connection.observe(&WsEvent::Opened);
        host.ready();
        host.suspend();
        assert_eq!(host.link(), LinkState::Down);
        assert!(host.outbox.is_empty() && !host.pending_ready);
        assert_eq!(host.seat(), PlayerId::new(1));
        host.connection.observe(&WsEvent::Opened);
        assert_eq!(host.link(), LinkState::Connecting);
        host.submit(PlayerAction::YesNo(true));
        host.seat_setting(baylee_view::SeatSetting::RequestHand(PlayerId::new(0)));
        assert!(host.outbox.is_empty());
        let mut received = Vec::new();
        let clock = Envelope {
            msg: Some(v1::envelope::Msg::ClockProbe(v1::ClockProbe::default())),
        };
        assert!(host.receive(clock, &mut received));
        assert_eq!(host.link(), LinkState::Connecting);
        let view = baylee_client_core::test_support::ViewBuilder::new(2).build();
        assert!(host.receive(
            update(&mut baylee_view::ViewSender::default(), &view),
            &mut received
        ));
        assert!(matches!(received.last(), Some(HostMessage::View(..))));
        assert_eq!(host.link(), LinkState::Up);
        assert!(host.outbox.is_empty());
    }

    fn update(sender: &mut baylee_view::ViewSender, view: &baylee_view::PlayerView) -> Envelope {
        Envelope {
            msg: Some(v1::envelope::Msg::StateDelta(v1::StateDelta {
                seq: view.seq,
                view_frame: sender.next(view),
                ..Default::default()
            })),
        }
    }

    /// After the curtain nothing asks for the time any more, unless something is
    /// downloaded beside the game: then the table's own answers say how the
    /// line is, until the download is over.
    #[test]
    fn the_line_is_measured_during_a_game_only_beside_a_download() {
        let mut host = NetworkHost::new(ticket("https://gateway.example"), None);
        host.connection.observe(&WsEvent::Opened);
        let mut received = Vec::new();
        let view = baylee_client_core::test_support::ViewBuilder::new(2).build();
        let mut sender = baylee_view::ViewSender::default();
        assert!(host.receive(update(&mut sender, &view), &mut received));
        let of = |msg| Envelope { msg: Some(msg) };
        let curtain = of(v1::envelope::Msg::Curtain(v1::Curtain::default()));
        assert!(host.receive(curtain, &mut received));
        // Lets `ms` go by on the host's clock and answers what it asks after
        // `rtt` more, if it is answered.
        let mut second = |host: &mut NetworkHost, ms: u64, rtt: Option<u64>| {
            host.clock_origin -= std::time::Duration::from_millis(ms);
            host.check_transport();
            let asked = host.outbox.drain(..).filter_map(|frame| match frame.msg {
                Some(v1::envelope::Msg::ClockProbe(probe)) => Some(probe.client_time_ms),
                _ => None,
            });
            let asked: Vec<_> = asked.collect();
            for client_time_ms in &asked {
                let Some(rtt) = rtt else { break };
                host.clock_origin -= std::time::Duration::from_millis(rtt);
                let answer = v1::ClockProbe {
                    client_time_ms: *client_time_ms,
                    server_time_ms: 1,
                };
                assert!(host.receive(of(v1::envelope::Msg::ClockProbe(answer)), &mut received));
            }
            asked.len()
        };
        assert_eq!(second(&mut host, 1_000, Some(20)), 0, "a game in silence");
        host.measure(true);
        for _ in 0..3 {
            assert_eq!(second(&mut host, 1_000, Some(20)), 1);
        }
        assert!(host.late_ms() < 100, "{}", host.late_ms());
        for _ in 0..2 {
            assert_eq!(second(&mut host, 1_000, Some(900)), 1);
        }
        assert!(host.late_ms() >= 800, "{}", host.late_ms());
        for _ in 0..2 {
            second(&mut host, 1_000, Some(20));
        }
        assert!(host.late_ms() < 100, "well again: {}", host.late_ms());
        for _ in 0..4 {
            second(&mut host, 1_000, None);
        }
        assert!(host.late_ms() >= 2_000, "no answer: {}", host.late_ms());
        host.connection.open = false;
        assert_eq!(host.late_ms(), 0, "down is not crowded");
        host.connection.open = true;
        host.measure(false);
        assert_eq!(host.late_ms(), 0);
        assert_eq!(second(&mut host, 1_000, None), 0);
    }

    #[test]
    fn eliminated_seat_keeps_receiving_views_and_the_result_in_silence() {
        use baylee_engine::{
            choice::Pending,
            win::{EndReason, GameResult},
        };

        let mut host = NetworkHost::new(ticket("https://gateway.example"), None);
        host.connection.observe(&WsEvent::Opened);
        let mut received = Vec::new();
        let mut sender = baylee_view::ViewSender::default();
        let mut view = baylee_client_core::test_support::ViewBuilder::new(4).build();
        view.seat = host.seat();
        view.seats[3].loss = Some(baylee_view::LossCause::Life);
        assert!(host.receive(update(&mut sender, &view), &mut received));
        assert!(!host.read_only(), "someone else went out");
        host.ready();
        assert!(host.pending_ready);
        view.seq += 1;
        view.seats[1].loss = Some(baylee_view::LossCause::Life);
        assert!(host.receive(update(&mut sender, &view), &mut received));
        assert!(!host.watching(), "keep the player's seat and perspective");
        assert!(host.read_only());
        host.submit(PlayerAction::YesNo(true));
        host.seat_setting(baylee_view::SeatSetting::RequestHand(PlayerId::new(0)));
        host.ready();
        host.clock_origin -= std::time::Duration::from_secs(30);
        host.check_transport();
        assert!(!host.pending_ready);
        assert!(
            host.outbox.is_empty(),
            "no input, handshake or clock probes"
        );
        assert_eq!(host.link(), LinkState::Up);
        view.seq += 1;
        view.turn += 1;
        assert!(host.receive(update(&mut sender, &view), &mut received));
        assert!(matches!(received.last(), Some(HostMessage::View(v, _)) if **v == view));
        let end = Pending::GameOver(GameResult {
            winner: None,
            reason: EndReason::Draw,
        });
        let result = Envelope {
            msg: Some(v1::envelope::Msg::ChoiceRequest(v1::ChoiceRequest {
                seq: view.seq,
                pending: baylee_core::wire::encode(&end),
                ..Default::default()
            })),
        };
        assert!(host.receive(result, &mut received));
        assert!(matches!(received.last(), Some(HostMessage::Choice(p, _))
            if matches!(p.as_ref(), Pending::GameOver(GameResult { reason: EndReason::Draw, .. }))));
    }

    #[test]
    fn public_spectator_does_not_inherit_the_losses_of_the_camera_seat() {
        let watching = SeatTicket {
            watch: true,
            seat: PlayerId::new(0),
            ..ticket("https://gateway.example")
        };
        let mut host = NetworkHost::new(watching, None);
        host.connection.observe(&WsEvent::Opened);
        let mut view = baylee_client_core::test_support::ViewBuilder::new(3).build();
        view.seats[0].loss = Some(baylee_view::LossCause::Conceded);
        let mut sender = baylee_view::ViewSender::default();
        assert!(host.receive(update(&mut sender, &view), &mut Vec::new()));
        assert!(host.watching());
        host.suspend();
        assert_eq!(host.link(), LinkState::Down, "a public stream can redial");
    }

    #[test]
    fn eliminated_seat_cannot_resync_or_acquire_a_fresh_seat() {
        let mut host = NetworkHost::new(ticket("https://gateway.example"), None);
        host.connection.observe(&WsEvent::Opened);
        let mut view = baylee_client_core::test_support::ViewBuilder::new(3).build();
        view.seat = host.seat();
        view.seats[1].loss = Some(baylee_view::LossCause::Life);
        let mut sender = baylee_view::ViewSender::default();
        let mut received = Vec::new();
        assert!(host.receive(update(&mut sender, &view), &mut received));
        let broken = Envelope {
            msg: Some(v1::envelope::Msg::StateDelta(v1::StateDelta {
                view_frame: vec![0xff; 4],
                ..Default::default()
            })),
        };
        assert!(host.receive(broken, &mut received));
        assert!(matches!(host.link(), LinkState::Closed(_)));
        assert!(host.reconnect().is_err());
        assert!(host.outbox.is_empty() && host.pending.is_none());
    }

    #[test]
    fn a_seat_given_up_says_why_and_never_dials_again() {
        let mut host = NetworkHost::new(ticket("https://gateway.example"), None);
        host.connection.observe(&WsEvent::Opened);
        assert!(matches!(host.link(), LinkState::Up));
        let said = baylee_client_core::Phrase::WebElsewhere;
        host.close(said);
        assert!(matches!(host.link(), LinkState::Closed(why) if why == said));
        assert!(host.reconnect().is_err());
        assert!(host.outbox.is_empty() && host.pending.is_none());
    }

    fn ticket(gateway: &str) -> SeatTicket {
        SeatTicket {
            gateway: gateway.to_string(),
            game_id: "0199-abc".to_string(),
            seat: PlayerId::new(1),
            seat_token: "deadbeef".to_string(),
            watch: false,
        }
    }

    #[test]
    fn a_spectator_that_lost_a_frame_dials_for_the_whole_table() {
        let watching = SeatTicket {
            watch: true,
            ..ticket("http://127.0.0.1:9")
        };
        let mut host = NetworkHost::connect(watching).expect("a host");
        host.connection.dialling = false;
        host.ask_for_a_whole_view();
        assert!(!host.connection.dialling, "nothing was lost");
        let unreadable = Envelope {
            msg: Some(v1::envelope::Msg::StateDelta(v1::StateDelta {
                view_frame: vec![0xff; 4],
                ..Default::default()
            })),
        };
        assert!(host_message(unreadable, &mut host.views).is_none());
        host.ask_for_a_whole_view();
        assert!(host.connection.dialling, "its socket opens with the table");
        assert!(host.outbox.is_empty(), "and it says nothing to a table");
    }

    #[test]
    fn a_followed_table_buys_a_ticket_for_every_dial_and_forgets_the_bearer() {
        let bought = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let count = Arc::clone(&bought);
        let mut host = NetworkHost::followed(
            ticket("http://127.0.0.1:9"),
            Arc::new(move || {
                count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let (pending, give) = PendingTicket::promised();
                give(TicketAnswer::Unauthorized);
                pending
            }),
            None,
        );
        assert!(host.watching(), "it never sits");
        assert!(host.ticket.seat_token.is_empty());
        assert!(host.outbox.is_empty(), "it says nothing to the table");
        host.collect_ticket();
        assert_eq!(host.ticket_refusals, 1, "the right ended");
        host.redial().expect("a watcher may dial again");
        assert_eq!(bought.load(std::sync::atomic::Ordering::Relaxed), 2);
    }

    #[test]
    fn seat_ticket_diagnostics_redact_the_bearer() {
        let mut access = ticket("https://gateway.example");
        access.seat_token = "private-seat-bearer-must-never-appear".into();
        for debug in [format!("{access:?}"), format!("{access:#?}")] {
            assert!(!debug.contains(&access.seat_token));
            assert!(debug.contains("<redacted>"));
        }
    }

    #[test]
    fn a_plain_gateway_becomes_a_plain_socket() {
        assert_eq!(
            ticket("http://127.0.0.1:28766").socket_url("t1"),
            format!(
                "ws://127.0.0.1:28766/games/0199-abc/ws?ticket=t1&protocol={}",
                baylee_protocol::PROTOCOL_VERSION
            )
        );
    }

    /// A browser serves the client over TLS, so the socket has to be TLS too —
    /// a `ws://` socket from an `https://` page is blocked outright, and the
    /// failure looks like "the game never starts".
    #[test]
    fn a_tls_gateway_becomes_a_tls_socket() {
        assert_eq!(
            ticket("https://play.example/").socket_url("t1"),
            format!(
                "wss://play.example/games/0199-abc/ws?ticket=t1&protocol={}",
                baylee_protocol::PROTOCOL_VERSION
            )
        );
    }

    /// No socket address this client builds carries a secret (#294): not the
    /// seat's, not the session's. Every builder is handed a ticket, and the
    /// URLs are scanned for the tokens the client holds.
    #[test]
    fn no_socket_url_carries_a_token() {
        const SEAT_TOKEN: &str = "deadbeef";
        const SESSION: &str = "5e55105e55105e55";
        // The lobby's feed is held to the same in its own tests
        // (`lobby::tests::feed_url_carries_no_token`).
        let url = ticket("https://play.example").socket_url("tkt");
        assert!(url.contains("ticket=tkt"), "{url}");
        assert!(!url.contains("token="), "{url}");
        assert!(!url.contains(SEAT_TOKEN), "the seat token is in {url}");
        assert!(!url.contains(SESSION), "the session is in {url}");
    }
}
