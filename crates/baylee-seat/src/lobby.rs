//! The gateway's front door, as the bridge walks through it: a guest
//! account under the mind's name, a deck, a chair in a room, ready; or, for
//! a bridge its host's client started, the host's chair ticket, which sits
//! it down with its deck in one call and no account at all
//! ([`Lobby::redeem`]).
//!
//! Every call is an ordinary request a person's client makes, with the
//! session (or the chair ticket, or the seat token) in `Authorization` and
//! never in an address. A blocking HTTP
//! client on a blocking thread: the lobby is a handful of requests before a
//! game and one after a dropped socket, and the socket is the only thing
//! that has to be asynchronous.

use crate::deck::Deck;
use crate::mind::Disclosure;
use anyhow::{Context as _, anyhow, bail};
use serde::Deserialize;
use std::time::Duration;

#[path = "lobby_presence.rs"]
mod presence;

/// A gateway, by its HTTP address (`http://…` or `https://…`).
#[derive(Clone)]
pub struct Lobby {
    base: String,
    agent: ureq::Agent,
}

/// A chair taken: its number and the secret its socket is opened with.
#[derive(Clone)]
pub struct Chair {
    /// The game the chair is at.
    pub game_id: String,
    /// The chair's number.
    pub seat: usize,
    /// The seat token. Never logged, never in an address.
    pub seat_token: String,
}

impl std::fmt::Debug for Chair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Chair")
            .field("game_id", &self.game_id)
            .field("seat", &self.seat)
            .finish_non_exhaustive()
    }
}

/// A room as the listing shows it: what the bridge checks before it sits.
#[derive(Clone, Debug, Deserialize)]
pub struct Room {
    /// Whether the signed-in caller currently hosts this room.
    #[serde(default)]
    pub yours: bool,
    /// The room's id, which is the game's.
    pub id: String,
    /// `waiting`, `playing` or `over`.
    pub state: String,
    /// Whether the room asks for a password.
    #[serde(default)]
    pub locked: bool,
    /// The table's pace.
    #[serde(default)]
    pub clock: RoomClock,
    /// Includes the host's Same deck switch before this seat joins.
    #[serde(default)]
    pub setup: baylee_core::preset::RoomSetup,
    /// Only a seated participant can see the host's public rows.
    pub shared_deck: Option<baylee_core::deckrow::SharedDeck>,
    /// The chairs.
    #[serde(default)]
    pub seats: Vec<RoomSeat>,
}

/// The pace a room plays at.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
pub struct RoomClock {
    /// Seconds a question gets; `None` for an untimed table.
    #[serde(default)]
    pub decide_secs: Option<u32>,
}

/// One chair as the listing shows it.
#[derive(Clone, Debug, Deserialize)]
pub struct RoomSeat {
    /// The chair's number.
    pub seat: usize,
    /// `human` or `ai`.
    #[serde(default)]
    pub kind: String,
    /// Whether somebody sits in it.
    #[serde(default)]
    pub taken: bool,
    /// Whether it is the caller's.
    #[serde(default)]
    pub you: bool,
    /// Whether its player said ready.
    #[serde(default)]
    pub ready: bool,
}

impl Room {
    fn should_ready(&self) -> bool {
        (!self.setup.modes.same_deck || self.shared_deck.is_some())
            && self.seats.iter().any(|seat| seat.you && !seat.ready)
    }

    /// Whether the room is still being set up.
    #[must_use]
    pub fn waiting(&self) -> bool {
        self.state == "waiting"
    }

    /// Whether the game is on.
    #[must_use]
    pub fn playing(&self) -> bool {
        self.state == "playing"
    }

    /// Whether a person could sit down in it now.
    #[must_use]
    pub fn has_a_free_chair(&self) -> bool {
        self.seats
            .iter()
            .any(|seat| seat.kind == "human" && !seat.taken)
    }
}

/// What a guest signs in with.
#[derive(Clone, Debug, Default)]
pub struct GuestSignIn {
    /// The name other players see, with the mind's prefix.
    pub display_name: String,
}

/// A signed-in session. The token is never logged.
#[derive(Clone)]
pub struct Session {
    token: String,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Session(..)")
    }
}

impl Session {
    /// A session from a token handed over by something that signed in.
    #[must_use]
    pub const fn from_token(token: String) -> Self {
        Self { token }
    }

    /// The token, for a request's `Authorization` and nothing else.
    pub(crate) fn bearer(&self) -> &str {
        &self.token
    }
}

/// A chair ticket: the host's word that this bridge may sit in one chair of
/// its room (`docs/protocol/chairs.md` §"A host's chair for a seat
/// bridge"). Read from the bridge's stdin, shown to the gateway once as
/// `Authorization`, and never printed, logged or put in an address: its
/// `Debug` says only that there is one.
#[derive(Clone)]
pub struct ChairTicket(String);

impl std::fmt::Debug for ChairTicket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ChairTicket(..)")
    }
}

impl ChairTicket {
    /// The longest line read as a ticket. The gateway's are 64 hex digits.
    pub const MAX_LEN: usize = 128;

    /// The ticket on `line` (one line of stdin, its end trimmed).
    ///
    /// # Errors
    /// When the line is empty, too long, or holds anything but letters and
    /// digits; the error never quotes it.
    pub fn read(line: &str) -> anyhow::Result<Self> {
        let ticket = line.trim();
        if ticket.is_empty() {
            bail!("no chair ticket on stdin");
        }
        if ticket.len() > Self::MAX_LEN || !ticket.bytes().all(|b| b.is_ascii_alphanumeric()) {
            bail!("the line on stdin is not a chair ticket");
        }
        Ok(Self(ticket.to_string()))
    }
}

/// What the gateway says of a chair to the bridge that holds it
/// (`GET /lobby/games/{id}/chair`).
#[derive(Clone, Debug, Deserialize)]
pub struct ChairStatus {
    /// The chair's zero-based seat as authenticated by the Gateway.
    #[serde(default)]
    pub seat: Option<usize>,
    /// The public configuration and anonymous seats of an MCP table.
    #[serde(default)]
    pub mcp_table: Option<baylee_core::mcp::Table>,
    /// Whether the room's list currently refuses this MCP chair's deck.
    #[serde(default)]
    pub mcp_deck_blocked: bool,
    /// A host-assigned deck cannot be replaced by the delegated seat.
    #[serde(default)]
    pub mcp_deck_locked: bool,
    /// Whether this waiting chair has confirmed readiness at the gateway.
    #[serde(default)]
    pub ready: bool,
    /// This chair's final deck, including a host's saved-deck selection.
    /// Older gateways omit it and the bridge retains its submitted deck.
    #[serde(default)]
    pub deck: Option<Deck>,
    /// `waiting`, `playing` or `over`.
    pub state: String,
    /// Seconds a question gets; `None` for an untimed table.
    #[serde(default)]
    pub decide_secs: Option<u32>,
    /// The resolved format of the running rules session.
    #[serde(default)]
    pub rules_format: Option<baylee_core::preset::FormatId>,
}

/// What the gateway said when a chair's holder asked after it.
#[derive(Clone, Debug)]
pub enum ChairAnswer {
    /// The chair's room, as its holder sees it.
    Status(Box<ChairStatus>),
    /// The room is gone (`404`).
    Gone,
    /// The gateway does not take the chair's token now (`401`). That is the
    /// host having taken the chair back, the host's sign-in having ended
    /// (the chair was minted under it), and also a check the gateway could
    /// not make: it answers a failed Central check `401` too, so one is not
    /// yet the end of anything.
    Refused,
}

/// Safe reservation failure categories. Never forward a gateway response body
/// into the lobby or the local companion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReservationFailure {
    /// Connection error, malformed response or unsupported route.
    Gateway,
    /// The account session ended.
    Session,
    /// Delegation was disabled by the gateway operator.
    Disabled,
    /// The host has not authorised this delegate or the account cannot play.
    Denied,
    /// The offer or seat changed.
    Changed,
    /// Too many recent reservation attempts by this account.
    Limited,
}

/// The name a mind sits under: `prefix` + `name`, held to the gateway's
/// display-name rule (3 to 16 of `A-Z a-z 0-9 _ -`, a letter or digit at
/// each end).
///
/// # Errors
/// When the whole name breaks that rule.
pub fn seat_name(disclosure: Disclosure, name: &str) -> anyhow::Result<String> {
    let whole = format!("{}{name}", disclosure.prefix());
    let plain = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
    let fits = (3..=16).contains(&whole.len())
        && plain(whole.chars().next())
        && plain(whole.chars().next_back())
        && whole
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if !fits {
        bail!(
            "«{whole}» is not a name the gateway takes: 3 to 16 letters, digits, `_` or `-`, \
             a letter or digit at each end"
        );
    }
    Ok(whole)
}

impl Lobby {
    /// The gateway at `base` (`http://host:port`, no trailing slash needed).
    #[must_use]
    pub fn new(base: &str) -> Self {
        // No redirect is followed ([`Lobby::raw`] fails a 3xx): what the
        // gateway is asked is asked of the gateway named, and of no address
        // a `Location` names. A gateway on this machine is asked directly:
        // a proxy of the environment would only see its sessions.
        let builder = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(30)));
        let builder = if baylee_client_core::llmseat::is_loopback(base) {
            builder.proxy(None)
        } else {
            builder
        };
        let agent = builder.build().new_agent();
        Self {
            base: base.trim_end_matches('/').to_string(),
            agent,
        }
    }

    /// The gateway's HTTP address.
    #[must_use]
    pub fn base(&self) -> &str {
        &self.base
    }

    /// A guest account and its session (`POST /auth/guest`).
    ///
    /// # Errors
    /// When the gateway takes no guests or refuses the name.
    pub async fn guest(&self, sign_in: &GuestSignIn) -> anyhow::Result<Session> {
        let body = serde_json::json!({
            "display_name": sign_in.display_name,
            "lang": "en",
        });
        let answer = self.call("POST", "/auth/guest", None, Some(body)).await?;
        let token = answer.expect_ok("sign in as a guest")?.string("token")?;
        Ok(Session { token })
    }

    /// The session holder's public display name.
    ///
    /// # Errors
    /// When the gateway cannot verify this session.
    pub async fn session_name(&self, session: &Session) -> anyhow::Result<String> {
        self.call("GET", "/me", Some(&session.token), None)
            .await?
            .expect_ok("verify the session holder")?
            .string("display_name")
    }

    /// Stores `deck` under the session (`POST /decks`): its id.
    ///
    /// # Errors
    /// When the gateway refuses the deck.
    pub async fn upload(&self, session: &Session, deck: &Deck) -> anyhow::Result<String> {
        let answer = self
            .call("POST", "/decks", Some(&session.token), Some(deck.upload()))
            .await?;
        answer
            .expect_ok(&format!("store the deck {}", deck.name))?
            .string("deck_id")
    }

    /// Files a bug report under the session (`POST /reports`,
    /// `docs/feedback.md`): the service's id for it.
    ///
    /// # Errors
    /// When the gateway cannot be reached, or does not take it (no
    /// feedback service, a limit, a body it refuses).
    pub async fn report(
        &self,
        session: &Session,
        body: serde_json::Value,
    ) -> anyhow::Result<String> {
        let answer = self
            .call("POST", "/reports", Some(&session.token), Some(body))
            .await?;
        answer
            .expect_ok("file the game's reports")?
            .string("report_id")
    }

    /// Sends a report straight to the official gateway, as a client signed
    /// in nowhere does (`POST /client/reports`, `docs/feedback/service.md`
    /// §"Straight from a client"): no session, `body` sealed already. The
    /// status and, where it says them, the report's id or why not.
    ///
    /// # Errors
    /// When the gateway cannot be reached or answers with a redirect.
    pub async fn direct_report(&self, body: String) -> anyhow::Result<DirectAnswer> {
        let (status, answer) = self
            .raw(
                "POST",
                baylee_client_core::bugreport::DIRECT_PATH,
                None,
                Some(body.into_bytes()),
            )
            .await?;
        let answer: serde_json::Value = serde_json::from_slice(&answer).unwrap_or_default();
        let said = |field: &str| answer.get(field).and_then(serde_json::Value::as_str);
        Ok(DirectAnswer {
            status,
            report_id: said("report_id").map(str::to_string),
            error: said("error").map(|why| why.chars().take(300).collect()),
        })
    }

    /// The room `game_id`, as the listing shows it to this session.
    ///
    /// # Errors
    /// When the listing cannot be read.
    pub async fn room(&self, session: &Session, game_id: &str) -> anyhow::Result<Option<Room>> {
        #[derive(Deserialize)]
        struct Page {
            games: Vec<Room>,
        }
        let path = format!("/lobby/games?q={}&limit=50", escape(game_id));
        let answer = self.call("GET", &path, Some(&session.token), None).await?;
        let page: Page = serde_json::from_value(answer.expect_ok("read the lobby")?.body)
            .context("an unreadable lobby listing")?;
        Ok(page.games.into_iter().find(|room| room.id == game_id))
    }

    /// Opens a room with `seats` chairs and takes the first
    /// (`POST /lobby/games`): the chair.
    ///
    /// # Errors
    /// When the gateway refuses to open it.
    pub async fn open(
        &self,
        session: &Session,
        deck_id: &str,
        seats: usize,
        name: &str,
    ) -> anyhow::Result<Chair> {
        let body = serde_json::json!({ "deck_id": deck_id, "seats": seats, "name": name });
        let answer = self
            .call("POST", "/lobby/games", Some(&session.token), Some(body))
            .await?
            .expect_ok("open a room")?;
        Ok(Chair {
            game_id: answer.string("game_id")?,
            seat: answer.number("seat")?,
            seat_token: answer.string("seat_token")?,
        })
    }

    /// Sets a room's rules before anybody is ready (`POST …/configure`): a room
    /// opened without them holds the gateway's default of 40 life and a free
    /// mulligan, which is no constructed game.
    ///
    /// # Errors
    /// When the gateway refuses the update, or this session is not the host.
    pub async fn configure(
        &self,
        session: &Session,
        game_id: &str,
        update: &baylee_core::preset::RoomUpdate,
    ) -> anyhow::Result<()> {
        let path = format!("/lobby/games/{}/configure", escape(game_id));
        let body = serde_json::to_value(update).context("a room update")?;
        self.call("POST", &path, Some(&session.token), Some(body))
            .await?
            .expect_ok("configure a room")?;
        Ok(())
    }

    /// Takes a free chair in the room with the deck (`POST …/join`): the
    /// one `seat` names, else the first free one.
    ///
    /// # Errors
    /// When the room is full, started, locked or gone, or the chair named
    /// is taken.
    pub async fn join(
        &self,
        session: &Session,
        game_id: &str,
        deck_id: &str,
        password: Option<&str>,
        seat: Option<u32>,
    ) -> anyhow::Result<Chair> {
        let mut body = serde_json::json!({ "deck_id": deck_id, "password": password });
        if let Some(seat) = seat {
            body["seat"] = serde_json::json!(seat);
        }
        let path = format!("/lobby/games/{}/join", escape(game_id));
        let answer = self
            .call("POST", &path, Some(&session.token), Some(body))
            .await?
            .expect_ok("take a chair")?;
        Ok(Chair {
            game_id: game_id.to_string(),
            seat: answer.number("seat")?,
            seat_token: answer.string("seat_token")?,
        })
    }

    /// Hands this session its chair back with a new seat token
    /// (`POST …/seat`), for a seat token the table no longer takes.
    ///
    /// # Errors
    /// When the session is not at the table or the game is over.
    pub async fn take_back(&self, session: &Session, game_id: &str) -> anyhow::Result<Chair> {
        let path = format!("/lobby/games/{}/seat", escape(game_id));
        let answer = self
            .call(
                "POST",
                &path,
                Some(&session.token),
                Some(serde_json::json!({})),
            )
            .await?
            .expect_ok("take the chair back")?;
        Ok(Chair {
            game_id: game_id.to_string(),
            seat: answer.number("seat")?,
            seat_token: answer.string("seat_token")?,
        })
    }

    /// Says the chair is ready (`POST …/ready`).
    ///
    /// # Errors
    /// When the room refuses it.
    pub async fn ready(&self, session: &Session, game_id: &str) -> anyhow::Result<()> {
        let path = format!("/lobby/games/{}/ready", escape(game_id));
        self.call(
            "POST",
            &path,
            Some(&session.token),
            Some(serde_json::json!({ "ready": true })),
        )
        .await?
        .expect_ok("say ready")?;
        Ok(())
    }

    /// Starts the room, as its host (`POST …/start`).
    ///
    /// # Errors
    /// When not everyone is ready or the session is not the host.
    pub async fn start(&self, session: &Session, game_id: &str) -> anyhow::Result<()> {
        let path = format!("/lobby/games/{}/start", escape(game_id));
        self.call(
            "POST",
            &path,
            Some(&session.token),
            Some(serde_json::json!({})),
        )
        .await?
        .expect_ok("start the room")?;
        Ok(())
    }

    /// Gives the chair up (`POST …/leave`).
    ///
    /// # Errors
    /// When the gateway cannot be reached.
    pub async fn leave(&self, session: &Session, game_id: &str) -> anyhow::Result<()> {
        let path = format!("/lobby/games/{}/leave", escape(game_id));
        self.call(
            "POST",
            &path,
            Some(&session.token),
            Some(serde_json::json!({})),
        )
        .await?
        .expect_ok("leave the room")?;
        Ok(())
    }

    /// Says ready as soon as the room lets this seat, and returns once it
    /// counts as ready: at a table whose players share one deck, only after
    /// its host has named the list. A room its host started meanwhile plays
    /// with this seat in it, so it is as good as ready.
    ///
    /// # Errors
    /// When the room is gone, closed or refuses the seat.
    pub async fn be_ready(
        &self,
        session: &Session,
        game_id: &str,
        every: Duration,
    ) -> anyhow::Result<()> {
        loop {
            match self.room(session, game_id).await? {
                Some(room) if room.playing() => return Ok(()),
                Some(room) if room.waiting() => {
                    if room.should_ready() {
                        return self.ready_unless_playing(session, game_id).await;
                    }
                    if room.seats.iter().any(|seat| seat.you && seat.ready) {
                        return Ok(());
                    }
                    tokio::time::sleep(every).await;
                }
                Some(room) => bail!("the room {game_id} is {}", room.state),
                None => bail!("the room {game_id} is gone"),
            }
        }
    }

    /// Says ready. The gateway counts a host's own chair ready once it holds
    /// a deck, so the host may start the room before a slow bridge says so;
    /// that room plays, and the refusal means nothing.
    async fn ready_unless_playing(&self, session: &Session, game_id: &str) -> anyhow::Result<()> {
        let Err(refused) = self.ready(session, game_id).await else {
            return Ok(());
        };
        match self.room(session, game_id).await? {
            Some(room) if room.playing() => Ok(()),
            _ => Err(refused),
        }
    }

    /// Waits, looking every `every`, until the room's game is on, saying
    /// ready again whenever the room lists this session's chair as not
    /// ready: a host rearranging the table takes every player's yes back,
    /// and a bridge waiting on it would otherwise keep the room from ever
    /// starting (beta.5: "an LLM chair never shows Ready").
    ///
    /// # Errors
    /// When the room is gone or over before it starts, or refuses the yes.
    pub async fn wait_for_start(
        &self,
        session: &Session,
        game_id: &str,
        every: Duration,
    ) -> anyhow::Result<()> {
        loop {
            match self.room(session, game_id).await? {
                Some(room) if room.playing() => return Ok(()),
                Some(room) if room.waiting() => {
                    if room.should_ready() {
                        self.ready_unless_playing(session, game_id).await?;
                    }
                    tokio::time::sleep(every).await;
                }
                Some(room) => bail!("the room {game_id} is {}", room.state),
                None => bail!("the room {game_id} is gone"),
            }
        }
    }

    /// Sits down in chair `seat` of room `game_id` on its host's `ticket`,
    /// under `display_name` with `deck` (`POST …/chairs/{seat}/redeem`):
    /// the chair, and the seconds its table gives a question. No session:
    /// the host vouched for the chair, so a gateway that takes no guests
    /// seats the bridge all the same.
    ///
    /// # Errors
    /// When the ticket is refused (used, expired, for another chair, or its
    /// host gone) or the chair is no longer open; never quoting the ticket.
    pub async fn redeem(
        &self,
        ticket: &ChairTicket,
        game_id: &str,
        seat: u32,
        display_name: &str,
        deck: &Deck,
    ) -> anyhow::Result<(Chair, Option<u32>)> {
        let body = serde_json::json!({ "display_name": display_name, "deck": deck.upload() });
        let path = baylee_protocol::chair_redeem_path(&escape(game_id), seat);
        let answer = self
            .call("POST", &path, Some(&ticket.0), Some(body))
            .await?
            .expect_ok("sit down on the host's chair ticket")?;
        let decide_secs = answer
            .body
            .get("decide_secs")
            .and_then(serde_json::Value::as_u64)
            .and_then(|n| u32::try_from(n).ok());
        Ok((
            Chair {
                game_id: game_id.to_string(),
                seat: answer.number("seat")?,
                seat_token: answer.string("seat_token")?,
            },
            decide_secs,
        ))
    }

    /// The chair's room as the gateway tells the chair's holder
    /// (`GET …/chair`, the seat token as `Authorization`); `None` when the
    /// room is gone or no longer takes the token (the host took the chair
    /// back, or left). [`Lobby::chair`] keeps the two apart.
    ///
    /// # Errors
    /// When the gateway cannot be reached or answers otherwise.
    pub async fn chair_status(&self, chair: &Chair) -> anyhow::Result<Option<ChairStatus>> {
        Ok(match self.chair(chair).await? {
            ChairAnswer::Status(status) => Some(*status),
            ChairAnswer::Gone | ChairAnswer::Refused => None,
        })
    }

    /// The chair's room as the gateway tells the chair's holder, with a
    /// room that is gone (`404`) kept apart from a token it does not take
    /// now (`401`).
    ///
    /// # Errors
    /// When the gateway cannot be reached or answers otherwise.
    pub async fn chair(&self, chair: &Chair) -> anyhow::Result<ChairAnswer> {
        let path = format!("/lobby/games/{}/chair", escape(&chair.game_id));
        let answer = self
            .call("GET", &path, Some(&chair.seat_token), None)
            .await?;
        match answer.status {
            404 => return Ok(ChairAnswer::Gone),
            401 => return Ok(ChairAnswer::Refused),
            _ => {}
        }
        let status = answer.expect_ok("ask after the chair")?.body;
        Ok(ChairAnswer::Status(Box::new(
            serde_json::from_value(status).context("an unreadable chair status")?,
        )))
    }

    /// Says a chair taken on a host's ticket may play (`POST …/chair/ready`,
    /// the seat token as `Authorization`): its mind answered its check.
    ///
    /// # Errors
    /// When the gateway cannot be reached or refuses.
    pub async fn chair_ready(&self, chair: &Chair) -> anyhow::Result<()> {
        self.set_chair_ready(chair, true).await
    }

    /// Change readiness as the locally paired controller comes and goes.
    ///
    /// # Errors
    /// The room is unavailable, has started or refuses this seat.
    pub async fn set_chair_ready(&self, chair: &Chair, ready: bool) -> anyhow::Result<()> {
        let path = format!("/lobby/games/{}/chair/ready", escape(&chair.game_id));
        self.call(
            "POST",
            &path,
            Some(&chair.seat_token),
            Some(serde_json::json!({ "ready": ready })),
        )
        .await?
        .expect_ok("say the chair is ready")?;
        Ok(())
    }

    /// Assign a submitted deck to this waiting MCP chair.
    ///
    /// # Errors
    /// The gateway refuses the deck, the capability or the room state.
    pub async fn set_mcp_deck(&self, chair: &Chair, deck: &Deck) -> anyhow::Result<()> {
        self.set_mcp(chair, "deck", deck.upload()).await
    }

    /// Update the public presentation of this waiting MCP chair.
    ///
    /// # Errors
    /// The gateway refuses the profile, the capability or the room state.
    pub async fn set_mcp_profile(
        &self,
        chair: &Chair,
        profile: &baylee_core::mcp::Profile,
    ) -> anyhow::Result<()> {
        self.set_mcp(chair, "profile", serde_json::to_value(profile)?)
            .await
    }

    async fn set_mcp(
        &self,
        chair: &Chair,
        field: &str,
        body: serde_json::Value,
    ) -> anyhow::Result<()> {
        let path = format!("/lobby/games/{}/chair/mcp-{field}", escape(&chair.game_id));
        self.call("PUT", &path, Some(&chair.seat_token), Some(body))
            .await?
            .expect_ok("update the MCP chair")?;
        Ok(())
    }

    /// Reserve an empty casual chair for local MCP.
    ///
    /// # Errors
    /// The gateway or chair is unavailable, or the host lacks permission.
    pub async fn reserve_mcp(
        &self,
        host: &Session,
        game_id: &str,
        seat: u8,
        offer_id: Option<&str>,
    ) -> Result<Chair, ReservationFailure> {
        use ReservationFailure as Failure;
        let path = baylee_protocol::mcp_chair_path(&escape(game_id), u32::from(seat));
        let answer = self
            .call(
                "POST",
                &path,
                Some(host.bearer()),
                offer_id.map(|id| serde_json::json!({"offer_id":id})),
            )
            .await
            .map_err(|_| Failure::Gateway)?;
        match answer.status {
            200 if answer.number("seat").ok() == Some(usize::from(seat))
                && answer.string("game_id").ok().as_deref() == Some(game_id) => {}
            401 => return Err(Failure::Session),
            403 if answer.body.get("error").and_then(serde_json::Value::as_str)
                == Some("this gateway hands no chair to a seat bridge") =>
            {
                return Err(Failure::Disabled);
            }
            403 => return Err(Failure::Denied),
            409 => return Err(Failure::Changed),
            429 => return Err(Failure::Limited),
            _ => return Err(Failure::Gateway),
        }
        Ok(Chair {
            game_id: game_id.into(),
            seat: usize::from(seat),
            seat_token: answer.string("seat_token").map_err(|_| Failure::Gateway)?,
        })
    }

    /// Gives a chair taken on a host's ticket back before the game
    /// (`POST …/chair/leave`, the seat token as `Authorization`).
    ///
    /// # Errors
    /// When the gateway cannot be reached or refuses.
    pub async fn leave_chair(&self, chair: &Chair) -> anyhow::Result<()> {
        let path = format!("/lobby/games/{}/chair/leave", escape(&chair.game_id));
        self.call(
            "POST",
            &path,
            Some(&chair.seat_token),
            Some(serde_json::json!({})),
        )
        .await?
        .expect_ok("leave the chair")?;
        Ok(())
    }

    /// Files the bug report of a chair taken on a host's ticket, about its
    /// own game (`POST …/chair/report`, the seat token as `Authorization`,
    /// `docs/feedback.md`): the service's id for it. The gateway files it
    /// under the host's pseudonym, once a chair.
    ///
    /// # Errors
    /// When the gateway cannot be reached, or does not take it (no
    /// feedback service, a limit, a report already sent, a body it
    /// refuses).
    pub async fn chair_report(
        &self,
        chair: &Chair,
        body: serde_json::Value,
    ) -> anyhow::Result<String> {
        let path = format!("/lobby/games/{}/chair/report", escape(&chair.game_id));
        let answer = self
            .call("POST", &path, Some(&chair.seat_token), Some(body))
            .await?;
        answer
            .expect_ok("file the game's reports")?
            .string("report_id")
    }

    /// [`Lobby::be_ready`] for a chair held on its host's ticket. A chair
    /// whose host picks its deck waits for that deck, and reads it first.
    ///
    /// # Errors
    /// When the room is gone, closed or refuses the chair, or the deck its
    /// host picked cannot be read.
    pub async fn be_chair_ready(&self, chair: &Chair, every: Duration) -> anyhow::Result<()> {
        loop {
            match self.chair_status(chair).await? {
                Some(status) if status.state == "playing" => return Ok(()),
                Some(status) if status.state == "waiting" => {
                    if status.ready {
                        return Ok(());
                    }
                    if !status.mcp_deck_locked {
                        return self.chair_ready(chair).await;
                    }
                    if let Some(mut deck) = status.deck {
                        deck.resolve()?;
                        return self.chair_ready(chair).await;
                    }
                    tokio::time::sleep(every).await;
                }
                Some(status) => bail!("the room {} is {}", chair.game_id, status.state),
                None => bail!(
                    "the room {} is gone, or its host took the chair back",
                    chair.game_id
                ),
            }
        }
    }

    /// [`Lobby::wait_for_start`] for a chair taken on a host's ticket,
    /// asked with its seat token.
    ///
    /// # Errors
    /// When the room is gone, over, or no longer takes the chair before it
    /// starts.
    pub async fn wait_for_chair_start(&self, chair: &Chair, every: Duration) -> anyhow::Result<()> {
        loop {
            match self.chair_status(chair).await? {
                Some(status) if status.state == "playing" => return Ok(()),
                Some(status) if status.state == "waiting" => {
                    // A host can replace the shared list while we wait.
                    if status.mcp_deck_locked
                        && !status.ready
                        && let Some(mut deck) = status.deck
                    {
                        deck.resolve()?;
                        self.chair_ready(chair).await?;
                    }
                    tokio::time::sleep(every).await;
                }
                Some(status) => bail!("the room {} is {}", chair.game_id, status.state),
                None => bail!(
                    "the room {} is gone, or its host took the chair back",
                    chair.game_id
                ),
            }
        }
    }

    /// Register the signed-in seat's current Sealed pool. The room id
    /// accompanies the answer even if the table moved while the model worked.
    ///
    /// # Errors
    /// Refuses a missing or closed pool, an invalid reply or a failed request.
    pub async fn build_sealed(
        &self,
        session: &Session,
        settings: crate::llm::Settings,
        credentials: crate::llm::Credentials,
        budget: Duration,
    ) -> anyhow::Result<()> {
        let path = "/lobby/draft";
        let answer = self.call("GET", path, Some(&session.token), None).await?;
        let lobby: baylee_cards::draft::DraftLobby =
            serde_json::from_value(answer.expect_ok("read the draft")?.body)?;
        let table = lobby.current.context("no seated draft")?;
        let request =
            crate::deckbuild::sealed::build(&table, settings, credentials, budget).await?;
        self.call(
            "POST",
            path,
            Some(&session.token),
            Some(serde_json::to_value(request)?),
        )
        .await?
        .expect_ok("register the Sealed deck")?;
        Ok(())
    }

    /// A ticket for one upgrade of the seat's socket (`POST /ws-ticket`),
    /// read by the client's rule.
    pub async fn seat_ticket(&self, chair: &Chair) -> baylee_client_core::wsticket::TicketAnswer {
        use baylee_client_core::wsticket::{Socket, TicketAnswer};
        let body = Socket::Seat {
            game_id: &chair.game_id,
        }
        .request_body();
        let request = self.raw(
            "POST",
            baylee_protocol::WS_TICKET_PATH,
            Some(chair.seat_token.clone()),
            Some(body.into_bytes()),
        );
        match request.await {
            Ok((status, body)) => TicketAnswer::read(status, &body),
            Err(e) => TicketAnswer::Failed(format!("{e:#}")),
        }
    }

    async fn call(
        &self,
        method: &'static str,
        path: &str,
        bearer: Option<&str>,
        body: Option<serde_json::Value>,
    ) -> anyhow::Result<Answer> {
        let bytes = body.map(|body| body.to_string().into_bytes());
        let (status, body) = self
            .raw(method, path, bearer.map(ToString::to_string), bytes)
            .await?;
        let body = if body.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null)
        };
        Ok(Answer { status, body })
    }

    /// One request on a blocking thread: the status and the body.
    async fn raw(
        &self,
        method: &'static str,
        path: &str,
        bearer: Option<String>,
        body: Option<Vec<u8>>,
    ) -> anyhow::Result<(u16, Vec<u8>)> {
        let url = format!("{}{path}", self.base);
        let agent = self.agent.clone();
        let shown = format!("{method} {}", path.split('?').next().unwrap_or(path));
        tokio::task::spawn_blocking(move || -> anyhow::Result<(u16, Vec<u8>)> {
            let mut request = ureq::http::Request::builder().method(method).uri(&url);
            request = request.header(
                baylee_protocol::GAME_TYPES_HEADER,
                baylee_protocol::GAME_TYPES,
            );
            if let Some(bearer) = bearer {
                request = request.header("authorization", format!("Bearer {bearer}"));
            }
            let mut answer = match body {
                Some(body) => agent.run(
                    request
                        .header("content-type", "application/json")
                        .body(body)?,
                )?,
                None => agent.run(request.body(())?)?,
            };
            let status = answer.status().as_u16();
            // By its status alone, neither where it pointed nor its body.
            if answer.status().is_redirection() {
                bail!("the gateway answered {status}, a redirect, and the seat follows none");
            }
            let body = answer.body_mut().read_to_vec()?;
            Ok((status, body))
        })
        .await
        .map_err(|e| anyhow!("{shown}: {e}"))?
        .with_context(|| shown.clone())
    }
}

/// The official gateway's answer to a direct report
/// ([`Lobby::direct_report`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectAnswer {
    /// The HTTP status.
    pub status: u16,
    /// Central's id for the report, once it filed it (`201`).
    pub report_id: Option<String>,
    /// The gateway's sentence for why not, cut to 300 characters.
    pub error: Option<String>,
}

/// A gateway's answer, read as JSON.
struct Answer {
    status: u16,
    body: serde_json::Value,
}

impl Answer {
    /// The answer when it is a success, or the gateway's sentence for why
    /// not, with what was being done.
    fn expect_ok(self, doing: &str) -> anyhow::Result<Self> {
        if (200..300).contains(&self.status) {
            return Ok(self);
        }
        let why = self
            .body
            .get("error")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("no reason given");
        bail!("{doing}: the gateway answered {} ({why})", self.status)
    }

    fn string(&self, field: &str) -> anyhow::Result<String> {
        self.body
            .get(field)
            .and_then(serde_json::Value::as_str)
            .map(ToString::to_string)
            .ok_or_else(|| anyhow!("the gateway's answer has no `{field}`"))
    }

    fn number(&self, field: &str) -> anyhow::Result<usize> {
        self.body
            .get(field)
            .and_then(serde_json::Value::as_u64)
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(|| anyhow!("the gateway's answer has no `{field}`"))
    }
}

/// A room id or a card's name as a path segment or a query value: ids are
/// the gateway's own and plain, but one typed at a command line, or a name
/// a model wrote, need not be.
pub(crate) fn escape(text: &str) -> String {
    text.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seat_name_is_the_prefix_and_a_name_the_gateway_takes() {
        assert_eq!(seat_name(Disclosure::Llm, "claude").unwrap(), "LLM-claude");
        assert_eq!(seat_name(Disclosure::Net, "n1").unwrap(), "NET-n1");
        assert_eq!(
            seat_name(Disclosure::House, "house").unwrap(),
            "HOUSE-house"
        );
        assert_eq!(
            seat_name(Disclosure::Scripted, "scripted").unwrap(),
            "TEST-scripted"
        );
        assert!(
            seat_name(Disclosure::Llm, "").is_err(),
            "a prefix is not a name"
        );
        assert!(
            seat_name(Disclosure::Llm, "a-very-long-one").is_err(),
            "over 16"
        );
        assert!(seat_name(Disclosure::Llm, "two words").is_err());
        assert!(
            seat_name(Disclosure::Llm, "x-").is_err(),
            "a dash at the end"
        );
        // What the name is checked against at the table, too: each kind's
        // name is that kind's and no other's.
        for kind in Disclosure::ALL {
            let name = seat_name(kind, "x1").unwrap();
            for other in Disclosure::ALL {
                assert_eq!(
                    other.names(&name),
                    other == kind,
                    "«{name}» read as {other:?}"
                );
            }
        }
    }

    /// A gateway that answers with a redirect is followed nowhere: every
    /// call fails by the status alone, and the session goes to no other
    /// address.
    #[tokio::test]
    async fn a_redirect_is_not_followed() {
        let secret = "TEST-session-0123456789abcdef";
        let session = Session {
            token: secret.to_string(),
        };
        let moved = serde_json::json!({"error": "see LOCATION"});
        let deck = Deck::acceptance("Victory").unwrap();
        for status in [301, 302, 303, 307, 308] {
            let redirect = crate::testnet::redirect(status, &moved).await;
            let lobby = Lobby::new(&redirect.base);
            assert_eq!(lobby.agent.config().max_redirects(), 0);
            let posted = lobby.upload(&session, &deck).await.expect_err("a POST");
            let got = lobby.room(&session, "g1").await.expect_err("a GET");
            for error in [posted, got] {
                let said = format!("{error:#}");
                assert!(said.contains(&status.to_string()), "{said}");
                assert!(said.contains("redirect"), "{said}");
                assert!(!said.contains(secret), "the session: {said}");
                assert!(
                    !said.contains(&redirect.target_port),
                    "the location: {said}"
                );
                assert!(!said.contains("see "), "the body: {said}");
            }
            let chair = Chair {
                game_id: "g1".into(),
                seat: 0,
                seat_token: secret.into(),
            };
            let ticket = lobby.seat_ticket(&chair).await;
            assert!(
                matches!(&ticket, baylee_client_core::wsticket::TicketAnswer::Failed(why)
                    if why.contains(&status.to_string()) && !why.contains(secret)),
                "{ticket:?}"
            );
            assert_eq!(redirect.asked().len(), 3, "each call reached the gateway");
            assert_eq!(redirect.followed(), 0, "{status} was followed");
        }
    }

    /// A chair ticket is read off one line and is never shown again: not by
    /// `Debug`, and not by the sentence a bad line is refused with.
    #[test]
    fn a_chair_ticket_is_read_from_a_line_and_never_shown() {
        let secret = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let ticket = ChairTicket::read(&format!("{secret}\n")).expect("a ticket");
        assert_eq!(ticket.0, secret);
        assert_eq!(format!("{ticket:?}"), "ChairTicket(..)");
        assert!(ChairTicket::read("\n").is_err(), "an empty line");
        let long = "a".repeat(ChairTicket::MAX_LEN + 1);
        for bad in [format!("{secret} extra"), format!("{secret};"), long] {
            let said = format!("{:#}", ChairTicket::read(&bad).expect_err("refused"));
            assert!(!said.contains(secret), "{said}");
            assert!(!said.contains("aaaa"), "{said}");
        }
    }

    /// Every call made on a chair ticket fails by its status alone, and the
    /// ticket goes to no other address and into no error.
    #[tokio::test]
    async fn a_chair_ticket_is_not_followed_by_a_redirect_nor_quoted() {
        let secret = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";
        let ticket = ChairTicket::read(secret).unwrap();
        let moved = serde_json::json!({"error": "see LOCATION"});
        let deck = Deck::acceptance("Victory").unwrap();
        let redirect = crate::testnet::redirect(307, &moved).await;
        let lobby = Lobby::new(&redirect.base);
        let said = format!(
            "{:#}",
            lobby
                .redeem(&ticket, "g1", 1, "LLM-test", &deck)
                .await
                .expect_err("a redirect")
        );
        assert!(said.contains("redirect"), "{said}");
        assert!(!said.contains(secret), "the ticket: {said}");
        assert_eq!(redirect.followed(), 0);
    }

    #[test]
    fn an_id_is_escaped_for_an_address() {
        assert_eq!(escape("0193-abc_d"), "0193-abc_d");
        assert_eq!(escape("a b/c?"), "a%20b%2Fc%3F");
    }

    #[test]
    fn same_deck_guest_waits_to_read_the_list_before_saying_ready() {
        let mut room: Room = serde_json::from_value(serde_json::json!({
            "id": "shared", "state": "waiting", "setup": {"modes":{"same_deck":true}},
            "seats": [{"seat":1,"you":true}]
        }))
        .unwrap();
        assert!(!room.should_ready());
        room.shared_deck = Some(baylee_core::deckrow::SharedDeck::from_rows(
            &["60 Forest".into()],
            &[],
            &[],
        ));
        assert!(room.should_ready());
        room.seats[0].ready = true;
        assert!(!room.should_ready());
    }

    #[test]
    fn mcp_chair_distinguishes_host_assignment_from_a_ban_or_default() {
        let legacy: ChairStatus =
            serde_json::from_value(serde_json::json!({"state":"waiting"})).unwrap();
        assert!(!legacy.mcp_deck_locked);
        for locked in [true, false] {
            let current: ChairStatus = serde_json::from_value(serde_json::json!({
                "state":"waiting", "mcp_deck_locked":locked, "mcp_deck_blocked":!locked
            }))
            .unwrap();
            assert_eq!(current.mcp_deck_locked, locked);
            assert_eq!(current.mcp_deck_blocked, !locked);
        }
    }

    #[tokio::test]
    async fn mcp_claim_uses_the_user_session_and_exact_approved_offer() {
        use axum::{
            Router,
            body::Bytes,
            http::{HeaderMap, StatusCode},
            routing::post,
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let lobby = Lobby::new(&format!("http://{}", listener.local_addr().unwrap()));
        let app = Router::new().route(
            "/lobby/games/g1/chairs/2/mcp",
            post(|headers: HeaderMap, body: Bytes| async move {
                assert_eq!(headers["authorization"], "Bearer local-fixture");
                if !body.is_empty() {
                    let claim: serde_json::Value = serde_json::from_slice(&body).unwrap();
                    if claim != serde_json::json!({"offer_id":"approved"}) {
                        return (
                            StatusCode::FORBIDDEN,
                            axum::Json(serde_json::json!({"error":"private text"})),
                        );
                    }
                }
                (
                    StatusCode::OK,
                    axum::Json(
                        serde_json::json!({"seat":2,"game_id":"g1","seat_token":"chair-fixture"}),
                    ),
                )
            }),
        );
        let serving = tokio::spawn(async move { axum::serve(listener, app).await });
        let session = Session::from_token("local-fixture".into());
        for id in [None, Some("approved")] {
            let chair = lobby.reserve_mcp(&session, "g1", 2, id).await.unwrap();
            assert_eq!(chair.seat, 2);
            assert_eq!(chair.seat_token, "chair-fixture");
        }
        assert!(matches!(
            lobby.reserve_mcp(&session, "g1", 2, Some("stale")).await,
            Err(ReservationFailure::Denied)
        ));
        serving.abort();
        let _ = serving.await;
    }
}
