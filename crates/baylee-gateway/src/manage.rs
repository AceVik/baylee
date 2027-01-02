//! Administration from the game client (`docs/protocol/orders.md`
//! §"Administration from the client"): the internet's door to what this
//! gateway's administrators may see and do.
//!
//! It is a door of its own and smaller than the console's (`admin.rs`), which
//! stays on its loopback listener as it was: `/admin/…` on the public port
//! names nothing. Here are the counts, who is here and at which table, the
//! last hour's measurements, ending a running game, closing a waiting table
//! or a draft, and following a game unseen; and, each in a module of its own,
//! a period in counts (`statistics`, and what became of its cards, who won, when
//! people played, how their connections held, how the AIs did and what was
//! played: `card_use`, `balance`, `people`, `connections`, `ai_results`,
//! `modes`), the finished games (`games`), accounts
//! and bans (`players`), cards, their blocks and the sets (`cards`),
//! announcements and lines to a table (`notices`), how the tables stand and
//! taking a person out of a waiting room (`tables`), the machine and its database
//! over months (`machine`), the gateway's own log and what went wrong (`log`), what
//! wants an administrator and happened since they were last here (`today`), what is
//! set here (`settings`), with the maintenance (`maintenance`) and the store's
//! upkeep (`upkeep`), and what was ordered (`audit`).
//! Who may come in, the link to Central, sign-ins, tokens, model keys and terms
//! are not here, nothing here deletes anything, and nothing here reads a hand,
//! a chat line, a deck or an address.
//!
//! Every request goes through [`guard`], in this order:
//!
//! 1. a browser's marks, `Origin` or a `Sec-Fetch-*` header, are refused
//!    (`403`), and no answer carries a CORS header: the client is a program,
//!    and no page may drive this door with what a browser holds;
//! 2. the bearer is looked up. One this gateway does not know is `401` and
//!    counts against its address, and past [`MAX_FAILURES`] of them in
//!    [`FAILURE_WINDOW`] the answer is `429`. Only a refused bearer counts, and
//!    only against the next one it does not know: junk from an address many
//!    people share does not lock out the administrator among them;
//! 3. past [`MAX_REQUESTS`] a minute that session is `429`, whosever it is;
//! 4. it must be a live `admin` session (`401`), which Baylee Central gave to
//!    somebody who administers this gateway: on the official gateway Central's
//!    administrators, on any other the list its owner keeps at Central. A
//!    player's session is not one, nor is `BAYLEE_ADMIN_TOKEN`. Central must
//!    have vouched for it within [`PROOF_LASTS`]; the client renews that while
//!    its page is open, so a stolen bearer is worth minutes.
//!
//! Following a game and ending one ask for more: a token Central signed for
//! this very session, this act and this game within [`FRESH_SECS`] seconds
//! ([`proven`]). Central looks at the account, its session and its right when
//! it signs, so an administrator who was disabled or signed out everywhere gets
//! no such token from that moment on, and one signed just before is worth
//! nothing half a minute later, should Central's message to this gateway be
//! lost. Central also knows who plays a ranked match, whose chairs have only
//! pseudonyms here, and gives its players no token for it ([`same_match`]).
//!
//! Every other order asks for the same with a token of its own purpose, which
//! names the thing it is about and the value it gives it, and counts against the
//! same ten a minute (`orders`, which also has the operator's cap on what may be
//! ordered from here at all).
//!
//! Reading is not logged (owner, 18.12.2026), nor is following a game. Ending
//! one and every other order are, in the log and in the store's `audit`, with
//! the administrator's account at Central and without the words that were
//! typed.

mod activity;
mod ai_results;
mod audit;
mod balance;
mod card_use;
mod cards;
mod configuration;
mod connections;
mod decks;
mod detail;
mod games;
mod log;
mod looks;
pub(crate) mod machine;
pub(crate) mod maintenance;
mod minute;
mod modes;
mod notices;
mod orders;
mod own;
mod people;
mod period;
mod players;
mod range;
mod resources;
mod search;
mod settings;
mod statistics;
mod tables;
mod today;
pub(crate) mod updates;
pub(crate) mod upkeep;
mod wanted;

pub(crate) use games::unsettled;

use orders::Cap;
use period::{Counts, Searches, Turns};

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Json, Response};
use axum::routing::{get, post};
use central_crypto::jwt::{Act, ActClaim, GatewayClaims, ReplayCache};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::admin::{ConsoleLive, ConsoleStats, MetricsAsked, Most, Refusal, TableKind, Unlisted};
use crate::alerts::Alerts;
use crate::audit::Said;
use crate::central::{Administrator, Word};
use crate::metrics::MetricsSnapshot;
use crate::routes::watch::unseen::{self, Barred, barred};
use crate::{Shared, auth, err, wsticket};

/// How long refused bearers count against an address.
const FAILURE_WINDOW: Duration = Duration::from_secs(300);
/// Refused bearers from one address in [`FAILURE_WINDOW`].
const MAX_FAILURES: usize = 10;
/// Requests a minute of one session: an open page asks about thirty times.
const MAX_REQUESTS: usize = 240;
/// Games one session may end, and games it may begin to follow, a minute.
const MAX_ACTS: usize = 10;
/// How many pages of the pictures a followed table wears a session may read in a
/// minute, counted beside [`MAX_REQUESTS`]: one picture is up to 86 of them, and
/// three at once are fetched from Central for the whole gateway.
const MAX_ART_PAGES: usize = 900;
/// `admin` tokens remembered as used. Central gives one session about seven an
/// hour and one more for each act.
const MAX_SPENT: usize = 4096;
/// How long one reading of the lobby or of the measurements serves every
/// administrator who asks.
const SHARED_FOR: Duration = Duration::from_secs(1);
/// The most an answer lists; the rest is counted (`Unlisted`).
const MOST: Most = Most {
    players: 1000,
    tables: 500,
};
/// The largest body: a reason and a token.
const MAX_BODY_BYTES: usize = 4 * 1024;

/// How long Central's last word on a session is taken here, in seconds. The
/// client brings a new one well before.
pub(crate) const PROOF_LASTS: i64 = 15 * 60;

/// How old a token may be that following or ending a game is asked with.
const FRESH_SECS: i64 = 30;

/// What this door allows, and how much of it.
pub(crate) struct Limits {
    /// Whether a game may be followed unseen here (`BAYLEE_ADMIN_WATCH`).
    watching: bool,
    /// Whether whoever follows one is shown what the table hides
    /// (`BAYLEE_ADMIN_WATCH_EVERYTHING`).
    everything: bool,
    /// How much may be ordered from here (`BAYLEE_ADMIN_ORDERS`).
    orders: Cap,
    failures: auth::RateLimiter,
    requests: auth::RateLimiter,
    acts: auth::RateLimiter,
    /// Pages of the pictures of a followed table, by session.
    pictures: auth::RateLimiter,
    /// The tokens for an act that were used here, each held until it could no
    /// longer verify.
    spent: parking_lot::Mutex<ReplayCache>,
    /// The sums of the periods that were asked for last.
    sums: Sums,
    /// Who may count one.
    turns: Turns,
    /// Who may search the accounts by name.
    searches: Searches,
    /// Held by whoever writes the choice about updates.
    choosing: tokio::sync::Mutex<()>,
    /// Who carries out what the gateway cannot.
    hands: machine::orders::Hands,
    /// What wants an administrator now.
    pub(crate) alerts: Alerts,
    /// What the database last told of itself.
    database: machine::database::Held,
    inspection: minute::Minute<(), machine::database::DatabaseDetail>,
    /// What the store kept of the machine.
    machine: machine::Held,
    /// What the front page tells out of the store.
    today: today::Held,
    detail: detail::Cache,
    download: Held<log::LogAsked, Bytes>,
    hourly: minute::Minute<u16, log::ManageErrors>,
    daily: minute::Minute<u8, Vec<resources::DailyUse>>,
    range: range::Cache,
    find: Held<String, search::SearchResults>,
    activity: minute::Minute<uuid::Uuid, Vec<baylee_db::manage::activity::Group>>,
    live: Held<(), (Arc<ConsoleLive>, Unlisted)>,
    metrics: Held<Since, (Arc<MetricsSnapshot>, usize)>,
}

/// The last counts of each topic.
#[derive(Default)]
struct Sums {
    statistics: Counts<u16, statistics::ManageStatistics>,
    cards: Counts<u16, card_use::Table>,
    wanted: Counts<(), wanted::Table>,
    balance: Counts<(u16, bool), balance::ManageBalance>,
    people: Counts<u16, people::ManagePeople>,
    connections: Counts<u16, connections::ManageConnections>,
    ais: Counts<u16, ai_results::ManageAiResults>,
    modes: Counts<u16, modes::ManageModes>,
}

/// Which measurements were asked for: since when, and the game named.
type Since = (Option<u64>, Option<String>);

/// An answer that was just made, for whoever asks the same within
/// [`SHARED_FOR`]: many open pages cost what one does. Those who ask while it
/// is being made wait for it. It is forgotten then, asked for again or not.
struct Held<K, T>(Arc<tokio::sync::Mutex<Option<(tokio::time::Instant, K, T)>>>);

impl<K: PartialEq + Send + 'static, T: Clone + Send + 'static> Held<K, T> {
    fn new() -> Self {
        Self(Arc::default())
    }

    /// The answer to `asked`, from `make` where none is held.
    async fn or<E>(&self, asked: K, make: impl Future<Output = Result<T, E>>) -> Result<T, E> {
        self.for_time(asked, SHARED_FOR, make).await
    }

    async fn for_time<E>(
        &self,
        asked: K,
        duration: Duration,
        make: impl Future<Output = Result<T, E>>,
    ) -> Result<T, E> {
        let mut held = self.0.lock().await;
        if let Some((at, of, answer)) = held.as_ref()
            && *of == asked
            && at.elapsed() < duration
        {
            return Ok(answer.clone());
        }
        let answer = make.await?;
        *held = Some((tokio::time::Instant::now(), asked, answer.clone()));
        let holder = Arc::downgrade(&self.0);
        tokio::spawn(async move {
            tokio::time::sleep(duration).await;
            if let Some(holder) = holder.upgrade() {
                holder
                    .lock()
                    .await
                    .take_if(|(at, ..)| at.elapsed() >= duration);
            }
        });
        Ok(answer)
    }
}

/// Writes what several readers hold.
fn shared<T: Serialize, S: serde::Serializer>(held: &Arc<T>, to: S) -> Result<S::Ok, S::Error> {
    T::serialize(held, to)
}

impl Limits {
    /// From `BAYLEE_ADMIN_WATCH`, a game may be followed unseen unless it says
    /// `off`, and `BAYLEE_ADMIN_WATCH_EVERYTHING`, with the hidden cards only
    /// where it says `on`. `orders` is `BAYLEE_ADMIN_ORDERS` ([`Cap`]), and
    /// `supervised` whether a supervisor looks after this gateway's programs.
    /// `hands` carry out what the gateway cannot, and `connections` is how many
    /// lead to the store.
    ///
    /// # Errors
    /// A sentence for the operator when one of them says anything else; the
    /// gateway does not start.
    pub(crate) fn from_env(
        watch: Option<&str>,
        everything: Option<&str>,
        orders: Option<&str>,
        supervised: bool,
        hands: machine::orders::Hands,
        connections: u32,
    ) -> Result<Self, String> {
        let switch = |name: &str, said: Option<&str>, unset: bool| match said.map(str::trim) {
            None | Some("") => Ok(unset),
            Some("on") => Ok(true),
            Some("off") => Ok(false),
            Some(other) => Err(format!(
                "{name}: {other:?} is neither unset, \"on\" nor \"off\""
            )),
        };
        let watching = switch("BAYLEE_ADMIN_WATCH", watch, true)?;
        let everything = switch("BAYLEE_ADMIN_WATCH_EVERYTHING", everything, false)?;
        let minute = Duration::from_secs(60);
        Ok(Self {
            watching,
            everything,
            orders: Cap::from_env(orders, supervised)?,
            failures: auth::RateLimiter::new(FAILURE_WINDOW, MAX_FAILURES),
            requests: auth::RateLimiter::new(minute, MAX_REQUESTS),
            acts: auth::RateLimiter::new(minute, MAX_ACTS),
            pictures: auth::RateLimiter::new(minute, MAX_ART_PAGES),
            spent: parking_lot::Mutex::new(ReplayCache::new(MAX_SPENT)),
            sums: Sums::default(),
            turns: Turns::new(connections),
            searches: Searches::default(),
            choosing: tokio::sync::Mutex::default(),
            hands,
            database: machine::database::Held::default(),
            inspection: minute::Minute::default(),
            machine: machine::Held::default(),
            today: today::Held::default(),
            detail: detail::Cache::default(),
            download: Held::new(),
            hourly: minute::Minute::default(),
            daily: minute::Minute::default(),
            range: Held::new(),
            find: Held::new(),
            activity: minute::Minute::default(),
            live: Held::new(),
            metrics: Held::new(),
            alerts: Alerts::default(),
        })
    }

    /// Whether whoever follows a game unseen may be shown what its table hides.
    pub(crate) const fn shows_everything(&self) -> bool {
        self.everything
    }

    /// How many decks must have had a card, a commander or a colour identity for a
    /// sum to list it. A sum of one deck tells what is in it, and of two sums the
    /// difference does: so one is enough only where an administrator may read the
    /// decks themselves.
    pub(crate) const fn listed_from(&self) -> i64 {
        if self.everything { 1 } else { 5 }
    }

    /// Takes a token Central signed for an act, once: `false` when it was taken
    /// before, or while there is no room to remember one more.
    pub(crate) fn first_use(&self, token: &GatewayClaims, now: i64) -> bool {
        self.spent.lock().take(token, now).is_ok()
    }
}

/// The door's routes, guarded. Merged beside the public router's layers, so
/// that no CORS header is added to an answer.
pub(crate) fn routes(state: &Shared) -> Router {
    Router::new()
        .route("/manage/overview", get(overview))
        .route("/manage/live", get(live))
        .route("/manage/metrics", get(metrics))
        .route("/manage/games/{id}/close", post(close))
        .route("/manage/games/{id}/watch", post(watch))
        .merge(statistics::routes())
        .merge(range::routes())
        .merge(card_use::routes())
        .merge(balance::routes())
        .merge(people::routes())
        .merge(connections::routes())
        .merge(ai_results::routes())
        .merge(modes::routes())
        .merge(games::routes())
        .merge(players::routes())
        .merge(search::routes())
        .merge(activity::routes())
        .merge(decks::routes())
        .merge(detail::routes())
        .merge(looks::routes())
        .merge(cards::routes())
        .merge(wanted::routes())
        .merge(configuration::routes())
        .merge(notices::routes())
        .merge(tables::routes())
        .merge(machine::routes())
        .merge(resources::routes())
        .merge(log::routes())
        .merge(today::routes())
        .merge(settings::routes())
        .merge(audit::routes())
        .merge(own::routes())
        .route_layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .route_layer(axum::middleware::from_fn_with_state(state.clone(), guard))
        .route_layer(axum::middleware::map_response(sealed))
        .with_state(state.clone())
}

/// Nothing here is kept by a cache or shown in a page.
async fn sealed(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; frame-ancestors 'none'; sandbox"),
    );
    response
}

/// Whether Central's last word on `admin`'s session is recent enough, and the
/// session stands.
pub(crate) fn vouched(admin: &Administrator) -> bool {
    let now = crate::sessions::now();
    admin.live.stands(now)
        && admin
            .live
            .signed()
            .is_some_and(|signed| now.saturating_sub(signed.vouched_at()) <= PROOF_LASTS)
}

fn too_many(seconds: u64) -> Response {
    let mut refusal = err(StatusCode::TOO_MANY_REQUESTS, "too many attempts").into_response();
    refusal
        .headers_mut()
        .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
    refusal
}

/// See the module's documentation for the order.
async fn guard(
    State(state): State<Shared>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    mut request: Request,
    next: Next,
) -> Response {
    let headers = request.headers();
    if [
        header::ORIGIN.as_str(),
        "sec-fetch-site",
        "sec-fetch-mode",
        "sec-fetch-dest",
    ]
    .iter()
    .any(|mark| headers.contains_key(*mark))
    {
        return err(
            StatusCode::FORBIDDEN,
            "the administration takes no request from a browser",
        )
        .into_response();
    }
    let refused =
        || err(StatusCode::UNAUTHORIZED, "not an administrator's session").into_response();
    let Some(bearer) = crate::bearer_token(headers) else {
        return refused();
    };
    let digest = auth::token_digest(bearer);
    let Some(live) = state.sessions.by_bearer(&digest, crate::sessions::now()) else {
        let address = crate::rate_limit_ip(&state.trusted_proxies, peer.ip(), headers);
        if !state.manage.failures.allow(&address) {
            return too_many(FAILURE_WINDOW.as_secs());
        }
        return refused();
    };
    // Before the database is asked: a player's session may knock here too.
    let counted = if request.uri().path().ends_with("/look-art") {
        &state.manage.pictures
    } else {
        &state.manage.requests
    };
    if !counted.allow(&auth::hex_lower(live.key())) {
        return too_many(60);
    }
    let admin = match crate::central::administrator(&state, live).await {
        Ok(admin) => admin.filter(vouched),
        Err(status) => {
            return err(status, "the gateway's database is unavailable").into_response();
        }
    };
    let Some(admin) = admin else {
        return refused();
    };
    if request.uri().query().is_some_and(|q| q.len() > 2048) {
        return err(StatusCode::BAD_REQUEST, "query too long").into_response();
    }
    request.extensions_mut().insert(admin);
    next.run(request).await
}

/// Counts one act of `admin` and asks for Central's word of this moment on
/// their session, this act and this game (the module's documentation).
async fn proven(
    state: &Shared,
    admin: &Administrator,
    token: &str,
    act: Act,
    game_id: &str,
) -> Result<Word, Refusal> {
    orders::counted(state, admin)?;
    let game = uuid::Uuid::parse_str(game_id)
        .map_err(|_| err(StatusCode::NOT_FOUND, "no such table"))?
        .into_bytes();
    let act = ActClaim { act, game };
    match crate::central::proves(state, &admin.live, token, FRESH_SECS, act).await {
        Ok(Some(word)) => Ok(word),
        Ok(None) | Err(StatusCode::UNAUTHORIZED) => Err(err(
            StatusCode::FORBIDDEN,
            "Baylee Central did not confirm your right to do this to that game just now",
        )),
        Err(status) => Err(err(status, "Baylee Central's keys are not here yet")),
    }
}

/// Whether Central and this gateway mean the same match by a game, or both none:
/// `here` is the match it is for this gateway.
///
/// The chairs of a ranked match have pseudonyms here, so only Central knows
/// whether the administrator plays in it, and it gives a player of the match no
/// word. One that does not name the match says nothing about that.
fn same_match(here: Option<[u8; 16]>, word: &Word) -> Result<(), Refusal> {
    if here == word.ranked_match {
        Ok(())
    } else {
        Err(err(
            StatusCode::FORBIDDEN,
            "Baylee Central did not confirm that you do not play in that ranked match",
        ))
    }
}

/// The ranked match `game` is, if it is one.
fn ranked_match(game: &crate::lobby::LobbyGame) -> Option<[u8; 16]> {
    game.ranked.as_ref().map(|ranked| ranked.id.into_bytes())
}

/// `GET /manage/overview`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageOverview {
    /// @description As what the caller administers this gateway: `central` for
    /// Baylee Central's administrators on the official gateway, `gateway` for
    /// an account its owner appointed at Central.
    /// @openapi enum: [central, gateway]
    role: &'static str,
    /// @description What may be ordered from the client here, as its operator
    /// says it (`BAYLEE_ADMIN_ORDERS`): `all`, `play` (people, cards, tables and
    /// announcements, and nothing about the gateway itself) or `off`. Absent
    /// from a gateway before 0.6.0: `play`.
    /// @openapi enum: [all, play, off]
    orders: Cap,
    /// @description The gateway's counts, as `GET /admin/stats` gives them.
    stats: ConsoleStats,
}

/// `GET /manage/overview`: this gateway's counts, for an administrator's
/// client.
///
/// @route GET /manage/overview
/// @scope public
/// @summary A gateway's counts, for its administrator
/// @description What this gateway holds now and the days before, in counts:
/// `GET /admin/stats`, asked for from the game client. The bearer is an
/// `admin` session (`POST /auth/central/admin`) Central vouched for within 15
/// minutes. A read is not logged.
/// @tag Administration
/// @security bearer
/// @return 401: `$ErrorBody` "The bearer is no administrator's session, or Central's last word on it is older than 15 minutes"
/// @return 403: `$ErrorBody` "A browser's request (`Origin` or `Sec-Fetch-*`), refused before the bearer is read"
/// @return 429: `$ErrorBody` "More than ten refused bearers from this address in five minutes, or 240 requests of this session in a minute"
/// @return-header 429 Retry-After: u64 "Seconds to wait"
/// @return 503: `$ErrorBody` "The gateway's database is unavailable"
async fn overview(State(state): State<Shared>) -> Result<Json<ManageOverview>, Refusal> {
    let official = state.central.get().is_some_and(|bridge| bridge.official());
    Ok(Json(ManageOverview {
        role: if official { "central" } else { "gateway" },
        orders: state.manage.orders,
        stats: crate::admin::stats_now(&state).await?,
    }))
}

/// `GET /manage/live`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageLive {
    #[serde(flatten, serialize_with = "shared")]
    live: Arc<ConsoleLive>,
    #[serde(flatten)]
    more: Unlisted,
    /// @description What the caller may do at each table, in the order of
    /// `tables`.
    acts: Vec<TableActs>,
}

/// What an administrator may do at one table.
/// @openapi
#[derive(Serialize)]
pub(crate) struct TableActs {
    /// @description The game's id.
    id: String,
    /// @description Why the caller may not follow it unseen; `null` when they
    /// may. `switched_off`: nobody may at this gateway (`BAYLEE_ADMIN_WATCH`).
    /// `before_update`: it started before the update that allows it.
    watch: Option<Barred>,
    /// @description Why the caller may not end or close it; `null` when they
    /// may. `not_playing` at a waiting table: it is no room of the lobby.
    close: Option<Barred>,
}

/// Why the administrator `account` may not end `game`, or close it while it
/// waits; `None` when they may.
///
/// A waiting room of the lobby has nobody who could lose by it. A table of
/// another kind that waits was made elsewhere, and whoever made it still counts
/// on it.
///
/// What ending one does to its players, by its kind:
/// - a room of the lobby or a table of the lab: nobody wins or loses;
/// - a ranked match: Central voids it, and nobody's rating moves;
/// - a challenge: its engine reports it void, and Central takes a void attempt
///   for none;
/// - an Adventure encounter and a Tower run: the player would lose what they
///   carry through it, so neither is ended from here.
fn close_barred(game: &crate::lobby::LobbyGame, account: &str) -> Option<Barred> {
    let playing = game.state == crate::lobby::LobbyState::Playing;
    if !playing && !crate::moderation::waiting_room(game) {
        Some(Barred::NotPlaying)
    } else if unseen::seated(game, account) {
        Some(Barred::Seated)
    } else if crate::moderation::two_hosts(game) {
        Some(Barred::TwoHosts)
    } else if matches!(TableKind::of(game), TableKind::Adventure | TableKind::Tower) {
        Some(Barred::OwnRules)
    } else {
        None
    }
}

/// `GET /manage/live`: who is here now and at which table.
///
/// @route GET /manage/live
/// @scope public
/// @summary Who is here now, and at which table, for an administrator
/// @description `GET /admin/live`, asked for from the game client: the
/// accounts here, since when and where, the tables with their chairs, and the
/// engine agents; and for each table what the caller may do at it. No address,
/// no hand and no chat. An administrator who follows a game unseen is in no
/// list here either. At most 1000 people and 500 tables, the waiting rooms and
/// the newest games first; `more_players` and `more_tables` count the rest. What
/// is read serves every reader for a second. A read is not logged.
/// @tag Administration
/// @security bearer
/// @return 401: `$ErrorBody` "The bearer is no administrator's session, or Central's last word on it is older than 15 minutes"
/// @return 403: `$ErrorBody` "A browser's request (`Origin` or `Sec-Fetch-*`), refused before the bearer is read"
/// @return 429: `$ErrorBody` "More than ten refused bearers from this address in five minutes, or 240 requests of this session in a minute"
/// @return-header 429 Retry-After: u64 "Seconds to wait"
/// @return 503: `$ErrorBody` "The gateway's database is unavailable"
async fn live(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
) -> Result<Json<ManageLive>, Refusal> {
    let read = async {
        let (live, more) = crate::admin::live_now(&state, MOST).await?;
        Ok::<_, Refusal>((Arc::new(live), more))
    };
    let (live, more) = state.manage.live.or((), read).await?;
    let account = admin.live.account();
    let watching = state.manage.watching;
    let drafting = state.drafts.at(account);
    let acts = {
        let lobby = state.lobby.lock();
        live.tables
            .iter()
            .map(|table| {
                let game = lobby.games.get(&table.id);
                let gone = Some(Barred::NotPlaying);
                let close = if table.kind == TableKind::Draft {
                    (drafting.as_ref() == Some(&table.id)).then_some(Barred::Seated)
                } else {
                    game.map_or(gone, |game| close_barred(game, account))
                };
                let close = if state.manage.orders.ends_games() {
                    close
                } else {
                    Some(Barred::SwitchedOff)
                };
                TableActs {
                    id: table.id.clone(),
                    watch: if watching {
                        game.map_or(gone, |game| barred(game, account))
                    } else {
                        Some(Barred::SwitchedOff)
                    },
                    close,
                }
            })
            .collect()
    };
    Ok(Json(ManageLive { live, more, acts }))
}

/// `GET /manage/metrics`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageMetrics {
    #[serde(flatten, serialize_with = "shared")]
    snapshot: Arc<MetricsSnapshot>,
    /// @description How many running games were measured beside those `now`
    /// lists.
    more_games: usize,
}

/// Leaves what is about the newest `most` games and counts the rest. An `id`
/// says when it was made.
fn newest<T>(list: &mut Vec<T>, most: usize, id: impl Fn(&T) -> &str) -> usize {
    let more = list.len().saturating_sub(most);
    list.sort_by(|a, b| id(b).cmp(id(a)));
    list.truncate(most);
    more
}

/// `GET /manage/metrics`: the last hour of measurements, or what is new of it.
///
/// @route GET /manage/metrics
/// @scope public
/// @summary A gateway's measurements, for its administrator
/// @description `GET /admin/metrics`, asked for from the game client: what the
/// machine, the gateway, its database and its games use, sampled every 5
/// seconds into an hour of memory. `since` leaves out what the page has. The
/// columns of one game come with `game`, never those of all of them. `now` lists
/// the newest 500 games and `more_games` counts the rest. What is read serves
/// every reader who asks the same for a second. A read is not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$MetricsAsked`
/// @return 400: "Not a moment, or a game's id over 64 characters"
/// @return 401: `$ErrorBody` "The bearer is no administrator's session, or Central's last word on it is older than 15 minutes"
/// @return 403: `$ErrorBody` "A browser's request (`Origin` or `Sec-Fetch-*`), refused before the bearer is read"
/// @return 429: `$ErrorBody` "More than ten refused bearers from this address in five minutes, or 240 requests of this session in a minute"
/// @return-header 429 Retry-After: u64 "Seconds to wait"
async fn metrics(
    State(state): State<Shared>,
    Query(asked): Query<MetricsAsked>,
) -> Result<Json<ManageMetrics>, Refusal> {
    use crate::metrics::Columns;
    if asked.game.as_ref().is_some_and(|id| id.len() > 64) {
        return Err(err(StatusCode::BAD_REQUEST, "not a game's id"));
    }
    let MetricsAsked { since, game } = asked;
    let games = game.clone().map_or(Columns::None, Columns::One);
    let read = async {
        let mut snapshot = crate::admin::metrics_now(&state, since, games);
        let more = snapshot.now.as_mut().map_or(0, |now| {
            let games = newest(&mut now.games, MOST.tables, |game| &game.game_id);
            games.max(newest(&mut now.relay, MOST.tables, |game| &game.game_id))
        });
        Ok::<_, Refusal>((Arc::new(snapshot), more))
    };
    let (snapshot, more_games) = state.manage.metrics.or((since, game), read).await?;
    Ok(Json(ManageMetrics {
        snapshot,
        more_games,
    }))
}

/// Reads a token into memory that is wiped when it is dropped.
fn secret<'de, D: serde::Deserializer<'de>>(body: D) -> Result<Zeroizing<String>, D::Error> {
    String::deserialize(body).map(Zeroizing::new)
}

/// What `POST /manage/games/{id}/close` takes.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManageClose {
    /// @description Why, in the administrator's words, which the players are
    /// shown: 1 to 200 characters after trimming, one line.
    reason: String,
    /// @description A token Baylee Central signed for ending exactly this
    /// game from this session within the last 30 seconds, not used before.
    /// @openapi type: string
    #[serde(deserialize_with = "secret")]
    token: Zeroizing<String>,
}

/// `POST /manage/games/{id}/close {"reason","token"}`: ends a running game or
/// closes a waiting table.
///
/// @route POST /manage/games/{id}/close
/// @scope public
/// @summary End a running game or close a waiting table, as its gateway's administrator
/// @description Closes a table the way `POST /admin/games/{id}/close` does. A
/// running game ends through its engine, every seat told why, nobody winning or
/// losing. A waiting room of the lobby and a draft are gone at once, and whoever
/// sat there reads why in the lobby's listing (`closed`); the matches a draft's
/// players are in end with it. A ranked match ended so has no result and moves no rating, and the attempt at
/// a challenge becomes void and counts for nothing. An Adventure encounter and a
/// Tower run are not ended from here: the player would lose by it. A waiting table
/// of any other kind than a room is not closed. Asked for with a
/// token Central signed at that moment, so an administrator whose account was
/// disabled or signed out everywhere cannot. Whoever sits at the table cannot
/// end it from here, a player of a ranked match gets no such token for it, and
/// nobody ends a match two hosts run together. Logged
/// with the administrator's account at Central.
/// @tag Administration
/// @security bearer
/// @path-param id: String "The game's id, or the draft's"
/// @body `$ManageClose`
/// @return 202: "The table was closed, or the game ended, by this order"
/// @return 400: `$ErrorBody` "Not an order to close (an unknown field included), or no reason, one over 200 characters or of two lines"
/// @return 401: `$ErrorBody` "The bearer is no administrator's session, or Central's last word on it is older than 15 minutes"
/// @return 403: `$ErrorBody` "A browser's request, or the token is not for this session, this act and this game, is older than 30 seconds, was used before, or was refused; or Central did not say that the caller does not play in this ranked match"
/// @return 404: `$ErrorBody` "No such table"
/// @return 409: `$ErrorBody` "The table is neither being played nor a waiting room, the game ended by its rules before the order came, another order for it is on its way, the caller sits at it or is in the draft it belongs to, two hosts run it, it is an Adventure encounter or a Tower run, or `BAYLEE_ADMIN_ORDERS` is `off`"
/// @return 413: "The body is over 4 KiB"
/// @return 429: `$ErrorBody` "As for a read, or more than ten games followed or ended in a minute"
/// @return 503: `$ErrorBody` "The gateway's database or Central's keys are unavailable"
/// @return 504: `$ErrorBody` "The engine has the order and did not answer within seven seconds; the game ends as soon as it does, or after two minutes"
async fn close(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
    Path(game_id): Path<String>,
    body: Bytes,
) -> Result<StatusCode, Refusal> {
    let order: ManageClose = serde_json::from_slice(&body).map_err(|_| {
        err(
            StatusCode::BAD_REQUEST,
            "send {\"reason\": \"…\", \"token\": \"…\"}",
        )
    })?;
    let reason = crate::moderation::reason_of(&order.reason, crate::moderation::MAX_CLOSE_REASON)?;
    if !state.manage.orders.ends_games() {
        return Err(orders::capped());
    }
    let word = proven(&state, &admin, &order.token, Act::Close, &game_id).await?;
    let account = admin.live.account();
    let why = if let Some(seated) = state.drafts.seats(&game_id, account) {
        same_match(None, &word)?;
        seated.then_some(Barred::Seated)
    } else {
        let lobby = state.lobby.lock();
        let game = lobby
            .games
            .get(&game_id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such table"))?;
        same_match(ranked_match(game), &word)?;
        close_barred(game, account)
    };
    if let Some(why) = why {
        return Err(err(StatusCode::CONFLICT, why.saying()));
    }
    let by = orders::by(&admin);
    let work = async {
        crate::moderation::close(&state, &game_id, &reason, by.clone()).await?;
        Ok(StatusCode::ACCEPTED)
    };
    crate::audit::written(&state, &by, &Said::to("game.close", &game_id), work).await
}

/// What `POST /manage/games/{id}/watch` takes.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WatchOrder {
    /// @description A token Baylee Central signed for following exactly this
    /// game from this session within the last 30 seconds, not used before.
    /// @openapi type: string
    #[serde(deserialize_with = "secret")]
    token: Zeroizing<String>,
}

/// What `POST /manage/games/{id}/watch` answers.
/// @openapi
#[derive(Serialize)]
struct WatchGrant {
    /// @description A single-use ticket for `/games/{id}/watch`.
    ticket: String,
    /// @description How many seconds it may wait to be used.
    expires_in: u64,
    /// @description Whether the socket can carry the hidden cards too
    /// (`everything=true`). While it is `false` the game is followed as a
    /// spectator sees it, and `withheld` says why.
    everything: bool,
    /// @description Why the hidden cards are not shown; `null` when they are.
    /// `switched_off`: the operator has not switched them on
    /// (`BAYLEE_ADMIN_WATCH_EVERYTHING`). `before_update`: the game began
    /// before the update that lets an engine send them.
    withheld: Option<unseen::Withheld>,
}

/// `POST /manage/games/{id}/watch {"token"}`: a ticket for an unseen
/// spectator's socket.
///
/// @route POST /manage/games/{id}/watch
/// @scope public
/// @summary Follow a running game unseen, as its gateway's administrator
/// @description A single-use ticket for `GET /games/{id}/watch`, whose socket
/// then carries the public table as a spectator sees it, and beside it, when
/// the operator switched that on (`BAYLEE_ADMIN_WATCH_EVERYTHING=on`) and the
/// socket asks with `everything=true`, what the table hides: every hand,
/// library and sideboard, and what lies face down. Whoever was given that takes
/// no chair at the table or its rematch. No chat. Nobody is told of it, the
/// count of spectators included, and a table closed to spectators can be followed too. Not where
/// the gateway's operator switched it off (`BAYLEE_ADMIN_WATCH=off`). Asked for
/// with a token Central signed at that moment. At most two games for an
/// administrator, two administrators for a game and eight sockets for a
/// gateway. The socket closes when the right ends: at once when Central
/// revokes the session, and 15 minutes after Central last vouched for it. Not
/// logged.
/// @tag Administration
/// @security bearer
/// @path-param id: String "The game's id"
/// @body `$WatchOrder`
/// @return 400: `$ErrorBody` "Not `{\"token\"}`"
/// @return 401: `$ErrorBody` "The bearer is no administrator's session, or Central's last word on it is older than 15 minutes"
/// @return 403: `$ErrorBody` "A browser's request, or the token is not for this session, this act and this game, is older than 30 seconds, was used before, or was refused; or Central did not say that the caller does not play in this ranked match"
/// @return 404: `$ErrorBody` "No such game"
/// @return 409: `$ErrorBody` "It is switched off at this gateway, the game is not being played or still starting, it started before the update that allows this, the caller sits at it or is in the draft it belongs to, two hosts run it, or it is an Adventure encounter, a Tower run or a challenge"
/// @return 413: "The body is over 4 KiB"
/// @return 429: `$ErrorBody` "As for a read, more than ten games followed or ended in a minute, or no place left"
/// @return 503: `$ErrorBody` "The gateway's database or Central's keys are unavailable, or no ticket is left"
async fn watch(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
    Path(game_id): Path<String>,
    body: Bytes,
) -> Result<Json<WatchGrant>, Refusal> {
    if !state.manage.watching {
        return Err(err(StatusCode::CONFLICT, Barred::SwitchedOff.saying()));
    }
    let order: WatchOrder = serde_json::from_slice(&body)
        .map_err(|_| err(StatusCode::BAD_REQUEST, "send {\"token\": \"…\"}"))?;
    let word = proven(&state, &admin, &order.token, Act::Watch, &game_id).await?;
    let withheld = {
        let lobby = state.lobby.lock();
        let game = lobby
            .games
            .get(&game_id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        same_match(ranked_match(game), &word)?;
        unseen::room(&lobby, &game_id, admin.live.account())?;
        unseen::withheld(game, state.manage.shows_everything())
    };
    let grant = wsticket::Grant::Unseen {
        game_id,
        session: admin.live.key().to_vec(),
    };
    let ticket = state
        .tickets
        .issue(grant, std::time::Instant::now())
        .map_err(|wsticket::Full| err(StatusCode::SERVICE_UNAVAILABLE, "too many open tickets"))?;
    Ok(Json(WatchGrant {
        ticket,
        expires_in: state.tickets.ttl().as_secs(),
        everything: withheld.is_none(),
        withheld,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby::{LobbyGame, LobbyState};

    #[test]
    fn a_game_is_followed_unseen_unless_the_operator_says_no() {
        let watching = |value| {
            Limits::from_env(
                value,
                None,
                None,
                false,
                machine::orders::Hands::default(),
                8,
            )
            .map(|limits| limits.watching)
        };
        for on in [None, Some(""), Some("on"), Some(" on ")] {
            assert_eq!(watching(on), Ok(true), "{on:?}");
        }
        assert_eq!(watching(Some("off")), Ok(false));
        for typo in ["no", "0", "false", "Off"] {
            assert!(watching(Some(typo)).is_err(), "{typo}");
        }
    }

    /// The hidden cards wait for the operator's word: silence is a no, and so is
    /// everything the gateway cannot read.
    #[test]
    fn the_hidden_cards_are_shown_only_where_the_operator_says_yes() {
        let shown = |value| {
            Limits::from_env(
                None,
                value,
                None,
                false,
                machine::orders::Hands::default(),
                8,
            )
            .map(|limits| limits.shows_everything())
        };
        for off in [None, Some(""), Some("off")] {
            assert_eq!(shown(off), Ok(false), "{off:?}");
        }
        assert_eq!(shown(Some("on")), Ok(true));
        for typo in ["yes", "1", "true", "On"] {
            let why = shown(Some(typo)).unwrap_err();
            assert!(why.starts_with("BAYLEE_ADMIN_WATCH_EVERYTHING:"), "{why}");
        }
    }

    /// A room that waits may be closed by whoever does not sit there; what else
    /// waits may not, and nothing that is over.
    #[test]
    fn only_a_room_is_closed_while_it_waits() {
        let close = |change: &dyn Fn(&mut LobbyGame)| {
            let mut game = LobbyGame::blank("waiting".into(), 0);
            game.seats = vec![crate::lobby::LobbySeat::open(0)];
            change(&mut game);
            close_barred(&game, "admin")
        };
        assert_eq!(close(&|_| ()), None);
        assert_eq!(close(&|game| game.parent = Some("before".into())), None);
        let sits = |game: &mut LobbyGame| game.seats[0].account_id = Some("admin".into());
        assert_eq!(close(&sits), Some(Barred::Seated));
        let drafts = |game: &mut LobbyGame| {
            game.state = LobbyState::Playing;
            game.pod = vec!["admin".into()];
        };
        assert_eq!(close(&drafts), Some(Barred::Seated), "of their own draft");
        let kept = Some(Barred::NotPlaying);
        assert_eq!(close(&|game| game.challenge = Some([1; 16])), kept);
        assert_eq!(close(&|game| game.state = LobbyState::Over), kept);
    }

    /// A Tower run and an Adventure encounter would cost their player what they
    /// carry; every other kind ends without a loser.
    #[test]
    fn a_game_is_ended_only_where_nobody_loses_by_it() {
        use baylee_protocol::execution::{Identity, Variant};
        type Change = fn(&mut LobbyGame);
        let close = |change: Change| {
            let mut game = LobbyGame::blank("ending".into(), 0);
            game.state = LobbyState::Playing;
            change(&mut game);
            (TableKind::of(&game), close_barred(&game, "admin"))
        };
        let tower: Change = |game| {
            game.execution = Some(Identity::native(Variant::Tower, "build", "revision", 1));
        };
        let adventure: Change = |game| {
            let party = crate::world::duel::Binding::new(uuid::Uuid::now_v7(), 1, Vec::new());
            game.world = Some(party.0);
        };
        assert_eq!(close(|_| ()), (TableKind::Room, None));
        assert_eq!(
            close(|game| game.challenge = Some([1; 16])),
            (TableKind::Challenge, None)
        );
        let kept = Some(Barred::OwnRules);
        assert_eq!(close(tower), (TableKind::Tower, kept));
        assert_eq!(close(adventure), (TableKind::Adventure, kept));
    }

    /// However many pages are open, one reading a second answers them; then it
    /// is forgotten.
    #[tokio::test(start_paused = true)]
    async fn one_reading_serves_everybody_who_asks_within_the_second() {
        let held = Held::<u8, u32>::new();
        let made = std::cell::Cell::new(0);
        let ask = |of| {
            held.or(of, async {
                made.set(made.get() + 1);
                Ok::<_, ()>(made.get())
            })
        };
        assert_eq!((ask(1).await, ask(1).await), (Ok(1), Ok(1)));
        assert_eq!(ask(2).await, Ok(2), "another question");
        tokio::time::sleep(SHARED_FOR * 2).await;
        assert!(held.0.lock().await.is_none(), "nothing is kept");
        assert_eq!(ask(2).await, Ok(3));
    }

    #[test]
    fn the_newest_games_are_measured_and_the_others_counted() {
        let mut games: Vec<String> = [2, 4, 1, 3]
            .map(|n| format!("019f0000-0000-7000-8000-{n:012}"))
            .into();
        assert_eq!(newest(&mut games, 3, String::as_str), 1);
        let left: Vec<_> = games.iter().map(|id| &id[id.len() - 1..]).collect();
        assert_eq!(left, ["4", "3", "2"]);
        assert_eq!(newest(&mut games, 3, String::as_str), 0);
    }
}
