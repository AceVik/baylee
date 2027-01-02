//! Shared gateway state, independent of startup and route assembly.
use super::{
    Arc, IpAddr, Lobby, Mutex, admission, art, auth, authmode, banlists, blocks, central,
    cosmetics, engine, keep, metrics, namebook, poolfacts, presence, record, registration, replays,
    report, routes, seathost, sessions, social, terms, texts, tower, wsticket,
};

/// Shared gateway state.
pub(super) struct AppState {
    /// Connection routing for the optional Adventure realm, with no world rules.
    pub(super) world: crate::world::Hub,
    pub(super) tower: Option<Arc<tower::Tower>>,
    pub(super) central: central::Link,
    pub(super) central_barrier: tokio::sync::RwLock<()>,
    /// Accounts, sessions, decks, links, preferences.
    ///
    /// `store.rs` is the only module that knows this is a database; every
    /// route here calls a function there and gets a plain struct back.
    pub(super) db: sea_orm::DatabaseConnection,
    /// Sockets open on `/agent/ws`, `/engine/ws` and `/seathost/ws` that
    /// have said no hello yet, per address (`connection::Stranger`): whatever
    /// they send is read before anything about them is known.
    pub(super) hellos: auth::Gauge,
    /// Open sockets, per account or seat token (`presence::socket_place`).
    pub(super) sockets: auth::Gauge,
    /// The same, per address (`connection::players`).
    pub(super) player_sockets: crate::connection::Places,
    /// Large request bodies on their way, per address (`whole_body`).
    pub(super) bodies: auth::Gauge,
    /// What administration from the client may cost (`manage.rs`).
    pub(super) manage: crate::manage::Limits,
    /// Spectators' tickets, per account: thirty a minute.
    pub(super) watch_tickets: auth::RateLimiter,
    /// Who is reading its whole shelf of decks now (`GET /decks`), per
    /// account, and how many may be at once on the gateway.
    pub(super) deck_shelves: auth::Gauge,
    pub(super) shelf_turns: tokio::sync::Semaphore,
    /// Which decks of the shared shelf break their format, for the hosts
    /// who choose from it (`routes/chair_decks.rs`).
    pub(super) shelf_verdicts: crate::routes::ShelfVerdicts,
    /// Past states of decks written, per account: each is kept, so six
    /// hundred an hour, far past what a builder session comes to.
    pub(super) deck_states: auth::RateLimiter,
    /// Lists of the cards an encrypted deck waits for, per account: thirty an
    /// hour (`routes/wanted.rs`).
    pub(super) wanted: auth::RateLimiter,
    /// Catalog searches, per account, and how many may be at once on the
    /// gateway: one letter takes a fifth of a second of a pool of eight.
    pub(super) search_limiter: auth::RateLimiter,
    pub(super) search_turns: tokio::sync::Semaphore,
    /// Rooms and games made, per account: 120 an hour.
    pub(super) game_limiter: auth::RateLimiter,
    pub(super) limiter: auth::RateLimiter,
    /// New guests per address in a day, beside [`Self::limiter`]: at this
    /// rate no address reaches [`DEFAULT_GUEST_CAP`] before its first guests
    /// lapse, so none can shut the guest door by itself.
    pub(super) guest_limiter: auth::RateLimiter,
    /// Wrong passwords at the doors of rooms and drafts.
    pub(super) door: crate::door::Tries,
    /// Every table. Shared, so that a socket can hold it without the rest.
    pub(super) lobby: Arc<Mutex<Lobby>>,
    pub(super) drafts: routes::draft::Host,
    /// What the people are told whose waiting table was closed.
    pub(super) closings: crate::closing::Closings,
    pub(super) ranked: crate::ranked::Host,
    pub(super) challenge_starts: tokio::sync::Mutex<()>,
    pub(super) challenge_owner: std::sync::atomic::AtomicBool,
    /// Who may come in new (`BAYLEE_REGISTRATION`): anybody (`open`) or
    /// nobody (`off`).
    pub(super) registration: registration::Registration,
    /// Who comes in: guests, Baylee Central's accounts, or both
    /// (`BAYLEE_AUTH_MODE` or the console, `authmode.rs`).
    pub(super) auth_mode: authmode::Setting,
    /// What this gateway calls itself to a client (`BAYLEE_GATEWAY_NAME`),
    /// already checked by [`display_name`]. `None` when unset, and the client
    /// names it by its address instead.
    pub(super) display_name: Option<String>,
    /// Where this build's source can be had (`BAYLEE_SOURCE_URL`, else the
    /// repository it was built from), already checked by [`source_url`].
    /// The AGPL's §13 offer, which `/source` and `/info` both carry.
    pub(super) source_url: String,
    /// This gateway's legal notice (Impressum), `BAYLEE_IMPRESSUM_URL`,
    /// already checked by [`impressum_url`]; `None` when unset. `/info`
    /// carries it for the client to link.
    pub(super) impressum_url: Option<String>,
    /// Proxies whose `X-Forwarded-For` header may be trusted for rate
    /// limiting (`BAYLEE_TRUSTED_PROXIES`, comma-separated IPs). Empty =
    /// the header is never trusted; anyone can set it, so trusting it
    /// blindly disables the brute-force defense.
    pub(super) trusted_proxies: Vec<IpAddr>,
    /// Every agent connected right now, and the games each was asked to run.
    ///
    /// Nothing here is persisted: an agent that reconnects is a new agent.
    /// Losing its control link closes its old game assignments; the agent
    /// stops and reaps those engines before reconnecting.
    pub(super) agents: Mutex<engine::Agents>,
    /// The server metrics the admin console shows (`metrics.rs`): an hour
    /// of samples in memory, and the public routes' request counter.
    pub(super) metrics: metrics::Metrics,
    /// Fires whenever anything in the lobby changed, so `/lobby/ws` can push
    /// instead of every client asking every two seconds.
    ///
    /// It carries no payload on purpose. What a change *means* differs per
    /// account — whose room it is, which chair is theirs, what they searched
    /// for — so the socket re-renders the listing for its own reader rather
    /// than trying to broadcast one answer to everybody.
    pub(super) lobby_changed: tokio::sync::broadcast::Sender<()>,
    /// The ids of accounts just deleted (#292), for the lobby sockets
    /// signed in as them to close. A lobby socket resolves its session once,
    /// when it opens, so nothing else would tell it.
    pub(super) departed: tokio::sync::broadcast::Sender<String>,
    /// Every session in memory: the state each of its sockets watches
    /// (`sessions.rs`). The check before a frame reaches an engine reads this.
    pub(super) sessions: sessions::Book,
    /// How many revocations one address may push here: the route is open to
    /// anyone, and a signature is worth checking only so often. Per address,
    /// so that a stranger spends its own budget and never Central's.
    pub(super) invalidate_limiter: auth::RateLimiter,
    /// How many gateway tokens one address may have checked: a sign-in and a
    /// refresh verify a signature here, for whoever sends one. Generous, since
    /// a household or a LAN party shares an address.
    pub(super) token_limiter: auth::RateLimiter,
    /// How many codes of a browser's sign-in are carried to Central, and for
    /// whom.
    pub(super) code_door: crate::central::CodeDoor,
    /// What the next value of a browser's cookie is made with.
    pub(super) next_cookie: crate::central::NextKey,
    /// The shared secret an agent proves itself with (`BAYLEE_AGENT_TOKEN`).
    ///
    /// Without one no agent may connect, and therefore no game can start: an
    /// unauthenticated control plane is a way to run processes on somebody
    /// else's machine.
    pub(super) agent_token: Option<String>,
    /// The websocket an engine is told to dial back on (`BAYLEE_ENGINE_URL`).
    ///
    /// Loopback by default, which is right for a single-box deployment and
    /// wrong the moment an agent runs somewhere else.
    pub(super) engine_url: String,
    /// The card catalog, when its schema could be applied.
    ///
    /// `None` is not "no database": `DATABASE_URL` is required and this
    /// process refuses to start without one, so by the time this field is
    /// built the connection already works. What it records is the *second*
    /// half failing on its own — most often a `unaccent` extension the role
    /// may not create — and that stays non-fatal, because card text is
    /// presentation. A gateway with `None` here plays every game and serves
    /// no card text; the client draws faces from what the engine projects.
    ///
    /// `GET /health` spells this apart from an empty one: `off` is this
    /// field, `empty` is a catalog nobody has ingested into.
    pub(super) catalog: Option<baylee_catalog::Catalog>,
    /// The pool's card text per language, until the catalog's data stamp
    /// moves. See `texts.rs`.
    pub(super) texts: texts::TextCache,
    /// The pool's table (`GET /pool/facts`), until the catalog's data stamp
    /// moves. See `poolfacts.rs`.
    pub(super) pool_facts: poolfacts::PoolFactsCache,
    /// Where the official ban lists stand against the catalog. See
    /// `banlists.rs`.
    pub(super) official_lists: banlists::OfficialLists,
    /// The answer of `GET /bans` and who may ask. See `bans/route.rs`.
    pub(super) bans: crate::bans::route::Cache,
    /// The disk mirror of card art (`BAYLEE_ART_PATH`, `off` to disable).
    ///
    /// An `Arc` of its own because the warming task outlives the request that
    /// started it: a table's pictures keep arriving while the room is still
    /// being arranged. See `art.rs` for why this is the layer that may warm
    /// every deck at a table and a client is not.
    pub(super) art: Arc<art::ArtCache>,
    /// Uploaded deck sleeves and playmats
    /// (`BAYLEE_DECK_IMAGE_PATH`, `off` to disable).
    ///
    /// An `Arc` because every upload and every read is handed to
    /// `spawn_blocking`: decoding a photograph on the runtime's thread
    /// would stall every socket the gateway is holding.
    pub(super) deck_images: Arc<cosmetics::Store>,
    /// Where `POST /reports` sends a report (#307), from
    /// `BAYLEE_FEEDBACK_URL`, `BAYLEE_FEEDBACK_TOKEN`, `BAYLEE_FEEDBACK_KEY`,
    /// and how many each account has sent.
    pub(super) feedback: report::Feedback,
    /// Reports waiting for a game's engine to send its record as it stands
    /// (#323); see `record.rs`.
    pub(super) record_flushes: record::Flushes,
    /// The mana streams for the Mana-AI (#574): `BAYLEE_TRAINING_KEY`, which
    /// the player keys are made under, and the hour's allowances.
    pub(super) training: routes::mana::Training,
    /// The running games kept in the database across a restart (`keep/`).
    pub(super) keeper: keep::Keeper,
    /// The unspent tickets a socket may be opened with (#294), in memory
    /// only; `BAYLEE_WS_TICKET_SECS` says how long each lives.
    pub(super) tickets: wsticket::Tickets,
    /// Until when (unix seconds) a socket may still be opened with its
    /// token in the query, as clients from before #294 do
    /// ([`wsticket::LEGACY_UNTIL`], or `0` for `BAYLEE_WS_LEGACY_TOKENS=off`).
    pub(super) legacy_until: u64,
    /// The unspent chair tickets hosts handed to their seat bridges
    /// (`chair.rs`), in memory only; `BAYLEE_CHAIR_TICKET_SECS` says how
    /// long each lives.
    pub(super) chair_tickets: wsticket::Tickets,
    /// Chair tickets asked for, per host, and redemptions tried, per
    /// address (`chair.rs`).
    pub(super) chair_limiter: auth::RateLimiter,
    /// Whether hosts may hand chairs to seat bridges at all
    /// (`BAYLEE_CHAIR_TICKETS=off` to disable), read by [`switched_on`].
    pub(super) chair_tickets_enabled: bool,
    /// The accounts that may open lab tables, and the tables they opened
    /// (`lab.rs`).
    pub(super) lab: crate::lab::Lab,
    /// Opt-in, bounded registry of Gateway-managed MCP seat workers.
    pub(super) hosted_mcp: Option<std::sync::Arc<crate::hosted_mcp::Hosted>>,
    /// The handles of the accounts seated in the lobby, read once each
    /// (`namebook.rs`).
    pub(super) names: namebook::NameBook,
    /// The accounts with a lobby socket open, as a count for
    /// `GET /lobby/stats` (`presence.rs`); memory only.
    pub(super) presence: presence::Presence,
    /// The limits and switches an administrator may set, and the operator's
    /// variables that decide them (`settings.rs`).
    pub(super) settings: crate::settings::Settings,
    /// When this process started serving (unix seconds), for the admin
    /// console's uptime.
    pub(super) started_at: u64,
    /// The terms of use a player accepts (WG-1): published in the console,
    /// else `BAYLEE_TERMS_PATH`, else the default; and what Baylee Central
    /// confirmed of them (`terms.rs`).
    pub(super) terms: terms::Book,
    /// The seat agents connected now, and their hosted profiles
    /// (`seathost.rs`); memory only.
    pub(super) seathosts: Mutex<seathost::Registry>,
    /// The secret a seat agent proves itself with
    /// (`BAYLEE_SEATHOST_TOKEN`); none, and no hosted model is offered.
    pub(super) seathost_token: Option<String>,
    /// Where a hosted seat's bridge dials (`BAYLEE_SEATHOST_BRIDGE_URL`,
    /// else this gateway's loopback port).
    pub(super) seathost_bridge_url: String,
    /// The file whose existence stops every new game
    /// (`BAYLEE_ADMISSION_HOLD`, `admission.rs`), for a deploy draining
    /// every agent's games.
    pub(super) admission: admission::Hold,
    /// The maintenance an administrator ordered, planned or under way
    /// (`maintenance.rs`).
    pub(super) maintenance: crate::maintenance::Maintenance,
    /// Whether the store is being tidied up (`manage/upkeep.rs`).
    pub(super) upkeep: crate::manage::upkeep::Upkeep,
    /// How much the log says, and which part of it says more for a while.
    pub(super) log: crate::logdetail::LogDetail,
    /// What the administration tells players: announcements and lines to a
    /// table (`announce.rs`).
    pub(super) board: crate::announce::Board,
    /// The cards blocked on this gateway (`blocks.rs`).
    pub(super) blocks: blocks::Blocks,
    /// The replay jobs running now (`replays.rs`, `BAYLEE_REPLAY_JOBS`);
    /// memory only.
    pub(super) replay_jobs: replays::Jobs,
    /// Friends, presence and chat (`social/`, `BAYLEE_SOCIAL_KEEP_DAYS`); memory beside the database's tables.
    pub(super) social: social::Social,
    /// The supervisor that started this gateway, where one did
    /// (`supervised.rs`).
    pub(super) supervised: Option<crate::supervised::Supervised>,
    /// Only the staging gateway watches the desktop index.
    pub(super) staging_client: Mutex<Option<String>>,
    /// A supervised gateway's hold on its database (`hold.rs`).
    pub(super) hold: Option<crate::hold::Hold>,
}

impl AppState {
    /// Tell every open `/lobby/ws` that the lobby moved.
    ///
    /// Deliberately fire-and-forget and deliberately not inside the lobby
    /// lock: a send that nobody is listening to is an error this does not
    /// care about, and holding a mutex while waking sockets is how a lobby
    /// route ends up waiting on a slow client.
    pub(crate) fn lobby_moved(&self) {
        let _ = self.lobby_changed.send(());
    }

    /// The pool's table as a deck check reads it; `None` without a filled
    /// catalog, or while it cannot be read, and the check then says what it
    /// could not ask.
    pub(crate) async fn pool_table(&self) -> Option<Arc<baylee_catalog::PoolFacts>> {
        let catalog = self.catalog.as_ref()?;
        match self
            .pool_facts
            .get(catalog, crate::bans::council(&self.db))
            .await
        {
            Ok(held) => held.table.clone(),
            Err(e) => {
                tracing::warn!(%e, "reading the pool's table failed; a deck check goes without");
                None
            }
        }
    }

    /// Whether this gateway is connected to Baylee Central
    /// (`BAYLEE_CENTRAL_CONFIG_FILE`): how a Central sign-in reaches it.
    pub(crate) fn connected(&self) -> bool {
        self.central.is_some()
    }

    /// Who comes in now ([`authmode::Setting::current`]).
    pub(crate) fn auth_mode(&self) -> authmode::AuthMode {
        self.auth_mode.current(self.central.meant())
    }
}
