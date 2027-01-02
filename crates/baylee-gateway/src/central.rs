//! The gateway's link to Baylee Central: the operator's file
//! (`BAYLEE_CENTRAL_CONFIG_FILE`, the official gateway's migration bridge or
//! a registered credential pair), or a token an admin pasted into the console
//! (`link.rs`, baylee-central `central:docs/gateways/gateway-registry.md`
//! §"Gateway tokens"). Secrets are never logged.
#![forbid(unsafe_code)]

use crate::Shared;
use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use baylee_account::{CentralHttp, Endpoint, Token, wire};
use serde::Deserialize;
use std::{io::Read, sync::Arc, time::Duration};
use zeroize::Zeroizing;

mod calls;
mod challenges;
mod link;
mod place;
mod ranked_watch;
pub(crate) mod replays;
mod routes;
mod sync;
mod tokenfile;
mod transport;
mod trust;
mod webplay;
pub(crate) use calls::{
    Calls, MOST as MOST_CALLS, USUAL as USUAL_CALLS, routes as call_routes, spawn as spawn_calls,
};
pub(crate) use link::{console_routes, restore};
pub(crate) use routes::{Word, orders, proves, router};
pub(crate) use sync::spawn as spawn_sync;
pub(crate) use tokenfile::{spawn as spawn_token_file, token_file};
pub(crate) use webplay::{Door as CodeDoor, NextKey, spawn as spawn_web_play_look};

/// How many exchanges may be on their way to Central at once.
const IN_FLIGHT: usize = 16;

/// How long an attested Advent door waits in line for a place on the way.
const ADVENT_TURN: Duration = Duration::from_secs(2);

/// How many exchanges may be waiting or on their way at once. An exchange
/// holds a task and no thread, so this bounds a queue and nothing dearer. Only
/// the gateway's own business comes through here, a browser's session that is
/// carried on or ended included: no native session and no sign-in asks Central
/// anything (`docs/central-login.md` §"Sessions"), and a browser's, which does, has its own way
/// ([`webplay`]'s `door`).
const PENDING: usize = 256;

pub(crate) struct Bridge {
    profiles: replays::Profiles,
    http: CentralHttp,
    transport: transport::Transport,
    credential: Token,
    heartbeat: Option<Token>,
    metadata: Option<baylee_account::gateway::GatewayMetadata>,
    legacy: bool,
    in_flight: tokio::sync::Semaphore,
    visiting: tokio::sync::Semaphore,
    pending: tokio::sync::Semaphore,
    /// Central's keys and what it revoked, for this link.
    trust: trust::Trust,
    /// Wakes the catch-up early: a gap was seen, or the heartbeat says behind.
    sync: tokio::sync::Notify,
    /// Central has taken this link's invalidate path.
    registered: std::sync::atomic::AtomicBool,
    /// Central serves a browser's sign-in to this link (`webplay`).
    web_play: std::sync::atomic::AtomicBool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    /// `live`, `staging` or a numeric-loopback development origin ([`place`]).
    endpoint: String,
    #[serde(default)]
    bridge: Option<Token>,
    #[serde(default)]
    origin: Option<String>,
    #[serde(default)]
    credential: Option<Token>,
    #[serde(default)]
    heartbeat: Option<Token>,
    #[serde(default)]
    metadata: Option<baylee_account::gateway::GatewayMetadata>,
}

/// The link as the gateway holds it: the bridge in use, if any. One from the
/// operator's file is fixed for the process; a pasted token's can be
/// replaced or removed while the gateway runs, so every user asks for the
/// bridge each time ([`Link::get`]) rather than keeping one.
pub(crate) struct Link {
    slot: std::sync::RwLock<Option<Arc<Bridge>>>,
    /// The operator's file set it; the console shows it and cannot change it.
    file: bool,
    /// Where a pasted token talks to: `BAYLEE_CENTRAL_ENDPOINT` ([`place`]), or
    /// where the operator's file says.
    endpoint: Endpoint,
    /// Its operator linked this gateway, whether or not the link stands now: a
    /// stored token that could not be read leaves no bridge and is no reason to
    /// let guests in.
    meant: std::sync::atomic::AtomicBool,
    /// Whether heartbeats report live activity counts via `GatewayPulse`
    /// (default true; opt out with `BAYLEE_CENTRAL_PULSE=0`).
    pulse: bool,
}

impl Link {
    /// The operator's file, if `BAYLEE_CENTRAL_CONFIG_FILE` names one; else
    /// empty until [`restore`] reads a pasted token from the database.
    pub(crate) fn from_env() -> Result<Self, ()> {
        let endpoint = place::from_env(std::env::var("BAYLEE_CENTRAL_ENDPOINT"))?;
        let bridge = Bridge::from_env()?;
        let endpoint = bridge
            .as_ref()
            .map_or(endpoint, |bridge| bridge.http.endpoint().clone());
        let pulse = pulse_enabled(std::env::var("BAYLEE_CENTRAL_PULSE").ok().as_deref());
        Ok(Self {
            file: bridge.is_some(),
            meant: std::sync::atomic::AtomicBool::new(bridge.is_some()),
            slot: std::sync::RwLock::new(bridge),
            endpoint,
            pulse,
        })
    }

    /// Whether periodic and immediate beats report live activity (`GatewayPulse`).
    pub(crate) const fn pulse_enabled(&self) -> bool {
        self.pulse
    }

    /// The Central this gateway belongs to.
    pub(crate) const fn endpoint(&self) -> &Endpoint {
        &self.endpoint
    }

    /// Baylee's website, where this gateway is registered and accounts are made.
    pub(crate) fn website(&self) -> &str {
        self.endpoint.site()
    }

    /// The bridge in use now, if any.
    pub(crate) fn get(&self) -> Option<Arc<Bridge>> {
        self.slot
            .read()
            .map_or(None, |slot| slot.as_ref().map(Arc::clone))
    }

    pub(crate) fn is_some(&self) -> bool {
        self.get().is_some()
    }

    /// Whether its operator linked this gateway, standing or not.
    pub(crate) fn meant(&self) -> bool {
        self.meant.load(std::sync::atomic::Ordering::Acquire)
    }

    fn mean(&self, linked: bool) {
        self.meant
            .store(linked, std::sync::atomic::Ordering::Release);
    }

    /// Whether the operator's file set the link (the console cannot change it).
    pub(crate) const fn fixed_by_file(&self) -> bool {
        self.file
    }

    /// This gateway is bound to `port`. In development it may be reached at an
    /// address nobody could write down before it bound, so a token for that
    /// address is for it. Live, its origins are the ones it was told.
    pub(crate) fn bound(&self, port: u16) {
        if let Some(bridge) = self.get()
            && !bridge.http.endpoint().is_deployed()
        {
            bridge
                .trust
                .add_audience(format!("http://127.0.0.1:{port}"));
        }
    }

    /// Use `bridge` from now on: a pasted token's, or none. A request that
    /// holds the earlier bridge finishes with it.
    fn set(&self, bridge: Option<Arc<Bridge>>) {
        if let Ok(mut slot) = self.slot.write() {
            self.mean(bridge.is_some());
            *slot = bridge;
        }
    }
}

#[derive(serde::Serialize)]
struct CentralAdventCompleteRequest {
    account_id: [u8; 16],
    year: u16,
    door: u8,
}

/// Why an attested Advent door was not credited: this bridge's own queue, or
/// what Central answered. It names no account and carries nothing Central
/// sent, so the route logs it whole (`routes::advent`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AdventRefusal {
    /// This bridge is not the official gateway's.
    NotOfficial,
    /// The bridge's queue was full.
    QueueFull,
    /// No place on the way to Central within [`ADVENT_TURN`].
    NoTurn,
    /// Central's answer, or that none came.
    Central(transport::Failure),
}

impl AdventRefusal {
    /// The status the gateway answers the player with, as for any exchange.
    pub(crate) const fn status(self) -> StatusCode {
        match self {
            Self::NotOfficial => StatusCode::FORBIDDEN,
            Self::QueueFull | Self::NoTurn => StatusCode::TOO_MANY_REQUESTS,
            Self::Central(failure) => match failure.error() {
                baylee_account::Error::Conflict => StatusCode::CONFLICT,
                baylee_account::Error::Busy => StatusCode::TOO_MANY_REQUESTS,
                baylee_account::Error::Rejected => StatusCode::UNAUTHORIZED,
                baylee_account::Error::TermsRequired => StatusCode::FORBIDDEN,
                baylee_account::Error::UpdateRequired | baylee_account::Error::Unavailable => {
                    StatusCode::SERVICE_UNAVAILABLE
                }
            },
        }
    }
}

impl std::fmt::Display for AdventRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotOfficial => f.write_str("not the official gateway's bridge"),
            Self::QueueFull => f.write_str("the bridge's queue to Central was full"),
            Self::NoTurn => write!(
                f,
                "no place on the way to Central within {}s",
                ADVENT_TURN.as_secs()
            ),
            Self::Central(failure) => failure.fmt(f),
        }
    }
}

/// Gateway-attested Advent door completion reply from Central `POST /v1/advent/complete`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CentralAdventCompletion {
    pub(crate) door_state: central_api::advent::DoorState,
    pub(crate) reward: central_api::advent::Reward,
}

impl Bridge {
    /// The host credential can present only an owner's time-limited invitation.
    pub(crate) async fn casual_appearance(
        &self,
        request: central_api::advent::table::HostRequest,
    ) -> Result<central_api::advent::table::HostResponse, StatusCode> {
        match self.exchange(wire::Request::AdventHost { request }).await? {
            wire::Response::AdventHost { response } => Ok(response),
            _ => Err(StatusCode::SERVICE_UNAVAILABLE),
        }
    }

    /// Central authenticates this host credential and its current ranked verification.
    pub(crate) async fn ranked(
        &self,
        request: central_api::ranked::HostRequest,
    ) -> Result<central_api::ranked::HostResponse, StatusCode> {
        match self.exchange(wire::Request::RankedHost { request }).await? {
            wire::Response::RankedHost { response } => Ok(response),
            _ => Err(StatusCode::SERVICE_UNAVAILABLE),
        }
    }

    /// Whether Central could not be reached when anything was last sent to
    /// it, less than `lately` ago.
    pub(crate) fn unreached(&self, lately: Duration) -> bool {
        self.transport.unreached(lately)
    }

    /// Gateway-attested Advent puzzle completion (`POST /v1/advent/complete`),
    /// restricted strictly to the official gateway bridge (`self.official()`).
    pub(crate) async fn complete_advent(
        &self,
        account_id: [u8; 16],
        year: u16,
        door: u8,
        accept_framing: bool,
    ) -> Result<CentralAdventCompletion, AdventRefusal> {
        if !self.official() {
            return Err(AdventRefusal::NotOfficial);
        }
        let queued = self
            .pending
            .try_acquire()
            .map_err(|_| AdventRefusal::QueueFull)?;
        let turn = tokio::time::timeout(ADVENT_TURN, self.in_flight.acquire())
            .await
            .map_err(|_| AdventRefusal::NoTurn)?
            .map_err(|_| AdventRefusal::QueueFull)?;
        let payload = CentralAdventCompleteRequest {
            account_id,
            year,
            door,
        };
        let answer = self
            .transport
            .post_json(
                "/v1/advent/complete",
                &payload,
                &self.credential,
                accept_framing,
            )
            .await;
        drop((turn, queued));
        answer.map_err(AdventRefusal::Central)
    }

    /// Has Central's assistant read a ban list the gateway could not
    /// (`POST /v1/assistant/ban-list`), under the official gateway's own
    /// credential. It takes no turn from the players' business: it is asked
    /// at most once a day and may take long.
    pub(crate) async fn read_ban_list(
        &self,
        question: &baylee_banlists::ask::Question,
    ) -> Result<baylee_banlists::ask::Answer, String> {
        /// What Central promises, and a little for the way.
        const PATIENCE: Duration = Duration::from_secs(95);
        if !self.official() {
            return Err("only the official gateway may ask the assistant".to_owned());
        }
        self.transport
            .post_json_once(
                "/v1/assistant/ban-list",
                question,
                &self.credential,
                PATIENCE,
                baylee_banlists::ask::MAX_ANSWER,
            )
            .await
            .map_err(|failure| match failure {
                transport::Failure::TimedOut => "the assistant did not answer in time".to_owned(),
                other => format!("the assistant did not read it: {other}"),
            })
    }

    #[cfg(test)]
    pub(crate) fn for_test(endpoint: Endpoint, credential: Token, official: bool) -> Arc<Self> {
        Arc::new(Self::on(
            endpoint,
            credential,
            None,
            None,
            official,
            Vec::new(),
        ))
    }

    /// Official challenge authority, never available to an ordinary gateway token.
    pub(crate) async fn challenge(
        &self,
        request: central_api::challenges::HostRequest,
    ) -> Result<central_api::challenges::HostResponse, StatusCode> {
        if !self.official() {
            return Err(StatusCode::FORBIDDEN);
        }
        match self
            .exchange(wire::Request::ChallengeHost { request })
            .await?
        {
            wire::Response::ChallengeHost { response } => Ok(response),
            _ => Err(StatusCode::SERVICE_UNAVAILABLE),
        }
    }
    fn from_env() -> Result<Option<Arc<Self>>, ()> {
        let Some(path) = std::env::var_os("BAYLEE_CENTRAL_CONFIG_FILE") else {
            return Ok(None);
        };
        let mut bytes = Zeroizing::new(Vec::new());
        std::fs::File::open(path)
            .map_err(|_| ())?
            .take(4097)
            .read_to_end(&mut bytes)
            .map_err(|_| ())?;
        if bytes.len() > 4096 {
            return Err(());
        }
        let settings: Settings = serde_json::from_slice(&bytes).map_err(|_| ())?;
        let endpoint = place::endpoint(&settings.endpoint)?;
        // Who a token may be for: the origin named, and the official bridge's
        // compiled origins, under either of which a client may ask.
        let mut audiences = if settings.bridge.is_some() {
            endpoint.official_origins()
        } else {
            Vec::new()
        };
        audiences.extend(settings.origin.clone());
        audiences.dedup();
        let (credential, heartbeat, metadata, legacy) = settings.validate(&endpoint)?;
        Ok(Some(Arc::new(Self::on(
            endpoint, credential, heartbeat, metadata, legacy, audiences,
        ))))
    }

    /// A bridge to `endpoint`, its queue empty, taking tokens for `audiences`.
    fn on(
        endpoint: Endpoint,
        credential: Token,
        heartbeat: Option<Token>,
        metadata: Option<baylee_account::gateway::GatewayMetadata>,
        legacy: bool,
        audiences: Vec<String>,
    ) -> Self {
        Self {
            transport: transport::Transport::new(&endpoint),
            trust: trust::Trust::new(endpoint.origin().to_owned(), audiences),
            http: CentralHttp::new(endpoint),
            credential,
            heartbeat,
            metadata,
            legacy,
            in_flight: tokio::sync::Semaphore::new(IN_FLIGHT),
            visiting: tokio::sync::Semaphore::new(4),
            profiles: replays::Profiles::default(),
            pending: tokio::sync::Semaphore::new(PENDING),
            sync: tokio::sync::Notify::new(),
            registered: std::sync::atomic::AtomicBool::new(false),
            web_play: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// A pasted gateway token's bridge: one token serves both its players'
    /// sign-ins and the heartbeat, for what its scopes allow; `metadata` is
    /// the directory entry it beats with, on the token's origin.
    fn from_token(
        endpoint: Endpoint,
        token: &Token,
        metadata: baylee_account::gateway::GatewayMetadata,
        origin: &str,
    ) -> Arc<Self> {
        Arc::new(Self::on(
            endpoint,
            Token::from_secret_bytes(token.to_secret_bytes()),
            Some(Token::from_secret_bytes(token.to_secret_bytes())),
            Some(metadata),
            false,
            vec![origin.to_owned()],
        ))
    }

    /// Whether Central has taken this link's invalidate path.
    fn registered(&self) -> bool {
        self.registered.load(std::sync::atomic::Ordering::Acquire)
    }

    fn mark_registered(&self) {
        self.registered
            .store(true, std::sync::atomic::Ordering::Release);
    }

    /// Fetches Central's keys if that may go now: on time, or ahead of time
    /// for a key not held, at most once a minute. A failed fetch keeps the
    /// keys held, and what it failed with goes nowhere.
    pub(crate) async fn refresh_keys(self: &Arc<Self>, unknown_key: bool) {
        if !self
            .trust
            .may_fetch_keys(crate::sessions::now(), unknown_key)
        {
            return;
        }
        let bridge = self.clone();
        let fetched = tokio::task::spawn_blocking(move || bridge.http.jwks()).await;
        if let Ok(Ok(document)) = fetched
            && let Ok(keys) = central_crypto::jwt::KeySet::from_jwks(&document)
        {
            self.trust.set_keys(keys, crate::sessions::now());
        }
    }

    /// Whether this is the official gateway's bridge, the one credential
    /// Central takes a report straight from a client under.
    pub(crate) const fn official(&self) -> bool {
        self.legacy
    }

    /// The address this gateway is registered at, where nobody outside its
    /// own network could reach it: Central could then send no player here. A
    /// local Central (development) reaches everything on this machine.
    pub(crate) fn address_nobody_reaches(&self) -> Option<String> {
        if self.legacy || !self.http.endpoint().is_deployed() {
            return None;
        }
        let website = url::Url::parse(&self.metadata.as_ref()?.website).ok()?;
        (!public_host(&website.host()?)).then(|| website.origin().ascii_serialization())
    }

    /// The address this gateway is registered at, where the link says one.
    pub(crate) fn registered_address(&self) -> Option<String> {
        let website = url::Url::parse(&self.metadata.as_ref()?.website).ok()?;
        Some(website.origin().ascii_serialization())
    }

    /// Files a report's metadata with Central under this gateway's own
    /// credential (`report::central`), blocking.
    pub(crate) fn file_report(
        &self,
        intake: &baylee_account::reports::ReportIntake,
    ) -> Result<[u8; 16], baylee_account::Error> {
        if intake.attribution.is_some() && !self.official() {
            return Err(baylee_account::Error::Rejected);
        }
        self.http.file_report(intake, &self.credential)
    }

    /// Sends a part `report` announced, under the same credential, blocking.
    pub(crate) fn put_report_part(
        &self,
        report: &[u8; 16],
        part: baylee_account::reports::Part,
        gzip: &[u8],
    ) -> Result<(), baylee_account::Error> {
        self.http
            .put_report_part(report, part, gzip, &self.credential)
    }

    /// Asks Central `request`: out of the queue, then in turn for a place on
    /// the way, and refused `429` at once or after two seconds in line. A
    /// refusal here says nothing about any session.
    async fn exchange(&self, request: wire::Request) -> Result<wire::Response, StatusCode> {
        // A registered gateway beats with its heartbeat token; the official
        // gateway's bridge beats with the bridge credential, for the
        // official directory entry alone (baylee-central
        // `central:docs/gateways/gateway-registry.md` §"Discovery,
        // heartbeats and administrators").
        let credential = if uses_heartbeat_credential(&request, self.legacy) {
            self.heartbeat.as_ref().ok_or(StatusCode::UNAUTHORIZED)?
        } else {
            &self.credential
        };
        let queued = self
            .pending
            .try_acquire()
            .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
        let turn = tokio::time::timeout(Duration::from_secs(2), self.in_flight.acquire())
            .await
            .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        let answer = self.transport.exchange(&request, Some(credential)).await;
        drop((turn, queued));
        answer.map_err(status_of)
    }
}

/// What the gateway makes of an answer that was no answer.
const fn status_of(error: baylee_account::Error) -> StatusCode {
    match error {
        baylee_account::Error::Conflict => StatusCode::CONFLICT,
        baylee_account::Error::Busy => StatusCode::TOO_MANY_REQUESTS,
        baylee_account::Error::Rejected => StatusCode::UNAUTHORIZED,
        // Central refusing this gateway's protocol is not a word about
        // any account: it says nothing, and sessions stand.
        baylee_account::Error::UpdateRequired | baylee_account::Error::Unavailable => {
            StatusCode::SERVICE_UNAVAILABLE
        }
        // A gateway's own credential is no account session; Central
        // never answers it so, and a 403 is the honest reading.
        baylee_account::Error::TermsRequired => StatusCode::FORBIDDEN,
    }
}

impl Settings {
    fn validate(
        self,
        endpoint: &Endpoint,
    ) -> Result<
        (
            Token,
            Option<Token>,
            Option<baylee_account::gateway::GatewayMetadata>,
            bool,
        ),
        (),
    > {
        if let Some(bridge) = self.bridge {
            if self.credential.is_some() || self.heartbeat.is_some() {
                return Err(());
            }
            // Only the separately provisioned official migration bridge has legacy authority.
            // Synthetic loopback fixtures deliberately use their isolated bridge credential.
            // Deployed, the bridge is the official gateway's at any of its compiled
            // origins (`Endpoint::official_origins`: the new one, and the one
            // it moved from, docs/central-login.md §"The official gateway's aliases").
            let official = endpoint.official_origins();
            if let Some(origin) = &self.origin {
                place::own_origin(endpoint, origin)?;
                if !official.is_empty() && !official.contains(origin) {
                    return Err(());
                }
            }
            // The official gateway's directory entry, sent with the bridge
            // credential. Its website lies on the bridge's origin: the
            // configured `origin`, or deployed without one any of the official
            // gateway's, as Central checks it.
            let metadata = match self.metadata {
                None => None,
                Some(mut metadata) => {
                    let origins = self.origin.map_or(official, |origin| vec![origin]);
                    metadata.version = env!("CARGO_PKG_VERSION").into();
                    if !origins
                        .iter()
                        .any(|origin| metadata.validate(origin).is_ok())
                    {
                        return Err(());
                    }
                    Some(metadata)
                }
            };
            return Ok((bridge, None, metadata, true));
        }
        let (Some(origin), Some(credential), Some(heartbeat), Some(mut metadata)) =
            (self.origin, self.credential, self.heartbeat, self.metadata)
        else {
            return Err(());
        };
        place::own_origin(endpoint, &origin)?;
        if credential.digest() == heartbeat.digest() {
            return Err(());
        }
        metadata.version = env!("CARGO_PKG_VERSION").into();
        metadata.validate(&origin).map_err(|_| ())?;
        Ok((credential, Some(heartbeat), Some(metadata), false))
    }
}

/// Whether `host` could be reached from outside, by its look alone: no name of
/// one network and no private address.
fn public_host(host: &url::Host<&str>) -> bool {
    match host {
        url::Host::Domain(name) => {
            let name = name.trim_end_matches('.');
            name.contains('.')
                && !["localhost", "local", "lan", "internal", "home", "arpa"]
                    .iter()
                    .any(|own| name.rsplit('.').next() == Some(own))
        }
        url::Host::Ipv4(ip) => {
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_unspecified()
                // Carrier-grade translation: 100.64.0.0/10.
                || (ip.octets()[0] == 100 && ip.octets()[1] & 0xC0 == 64))
        }
        url::Host::Ipv6(ip) => {
            !(ip.is_loopback()
                || ip.is_unspecified()
                || ip.is_unique_local()
                || ip.is_unicast_link_local())
        }
    }
}

/// Owned heartbeat task. Dropping it cancels periodic work; each blocking request
/// retains its permit until the bounded strict HTTP transport completes.
pub(crate) struct Heartbeat {
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    task: tokio::task::JoinHandle<()>,
}

impl Heartbeat {
    /// Beats every 30 seconds with the bridge in use then: a registered
    /// gateway's, a pasted token's, and the official one's when its bridge
    /// has `metadata`; nothing while there is none or it has no metadata.
    pub(crate) fn start(state: Shared) -> Self {
        let (stop, mut stopped) = tokio::sync::oneshot::channel();
        let task = tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(30));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                tokio::select! {
                    _ = &mut stopped => return,
                    _ = interval.tick() => {}
                }
                let Some(bridge) = state.central.get() else {
                    continue;
                };
                let Some(metadata) = bridge.metadata.clone() else {
                    continue;
                };
                // Network errors contain no operator-supplied diagnostics and never alter
                // authorization: directory liveness expires centrally if heartbeats stop.
                let beat = bridge.exchange(beat_request(&state, metadata)).await;
                // The answer names the last revocation: behind it, catch up now.
                if let Ok(wire::Response::GatewayHeartbeat { last_revocation }) = beat
                    && last_revocation > bridge.trust.applied()
                {
                    bridge.sync.notify_one();
                }
            }
        });
        Self {
            stop: Some(stop),
            task,
        }
    }
}

impl Drop for Heartbeat {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        self.task.abort();
    }
}

/// Whether `BAYLEE_CENTRAL_PULSE` allows reporting live activity counts.
/// Default is enabled; explicit `0`/`false`/`off`/`no` opts out to plain
/// `GatewayHeartbeat`.
fn pulse_enabled(raw: Option<&str>) -> bool {
    !raw.map(str::trim).is_some_and(|value| {
        value == "0"
            || value.eq_ignore_ascii_case("false")
            || value.eq_ignore_ascii_case("off")
            || value.eq_ignore_ascii_case("no")
    })
}

/// Registered gateways send both `GatewayHeartbeat` and `GatewayPulse` under
/// their separate heartbeat credential; the official legacy bridge uses its
/// bridge credential.
const fn uses_heartbeat_credential(request: &wire::Request, legacy: bool) -> bool {
    !legacy
        && matches!(
            request,
            wire::Request::GatewayHeartbeat { .. } | wire::Request::GatewayPulse { .. }
        )
}

/// What the activity reads from the lobby, taken while holding only the
/// lobby lock.
struct LobbyParts {
    /// The accounts in a chair of a running game
    /// ([`crate::lobby::Lobby::playing_accounts`]).
    playing: std::collections::BTreeSet<String>,
    /// The accounts a seat bridge answers for
    /// ([`crate::lobby::Lobby::bridging_accounts`]).
    bridging: std::collections::BTreeSet<String>,
    /// The ranked chairs by pseudonym, and whether an AI account holds each
    /// ([`crate::lobby::Lobby::ranked_chairs`]).
    ranked: std::collections::BTreeMap<String, bool>,
    /// Public tables waiting for players.
    tables: usize,
    /// Games running.
    games: usize,
}

/// Extracts lobby activity sets/counts while holding only the lobby lock.
fn lobby_activity_parts(lobby: &crate::lobby::Lobby) -> LobbyParts {
    LobbyParts {
        playing: lobby.playing_accounts(),
        bridging: lobby.bridging_accounts(),
        ranked: lobby.ranked_chairs(),
        tables: lobby
            .waiting()
            .filter(|game| game.public_in_lobby())
            .count(),
        games: lobby.running().count(),
    }
}

/// Combines open presence sockets and lobby sets into bounded activity
/// counts, of people (04.12.2026).
///
/// A ranked chair sits under a pseudonym of its own, one per match, and is
/// no player of its own: an AI account in four ranked duels holds four of
/// them, and a person in one is here under their own account as well (the
/// social socket stays open at the table, `docs/client.md` §"Friends and
/// chat"). So `players` counts the accounts with a socket open or a seat
/// bridge playing, and no ranked chair; `playing` counts those of them
/// seated in a running game, and the ranked chairs people hold. A chair
/// Central gave to an AI account is in neither: Central tells its AIs apart
/// and publishes them as a figure of its own (baylee-central
/// `central:docs/gateways/gateway-registry.md` §"Activity and the public
/// figures").
fn activity_from_parts(
    presence: &crate::presence::Presence,
    parts: &LobbyParts,
) -> central_api::gateway::GatewayActivity {
    let mut online = presence.accounts();
    online.extend(parts.bridging.iter().cloned());
    let people_in_ranked = parts
        .ranked
        .iter()
        .filter(|&(chair, &ai)| !ai && online.contains(chair))
        .count();
    online.retain(|account| !parts.ranked.contains_key(account));
    let playing = parts
        .playing
        .iter()
        .filter(|account| online.contains(*account))
        .count();
    clamp_activity(
        online.len(),
        playing.saturating_add(people_in_ranked),
        parts.tables,
        parts.games,
    )
}

/// Clamps raw counts to Central's `GatewayActivity::MOST` cap and enforces
/// `playing <= players`.
fn clamp_activity(
    players: usize,
    playing: usize,
    tables: usize,
    games: usize,
) -> central_api::gateway::GatewayActivity {
    use central_api::gateway::GatewayActivity;
    let cap = |count: usize| {
        u32::try_from(count)
            .unwrap_or(u32::MAX)
            .min(GatewayActivity::MOST)
    };
    let players = cap(players);
    let playing = cap(playing).min(players);
    GatewayActivity {
        players,
        playing,
        tables: cap(tables),
        games: cap(games),
    }
}

/// Reads the gateway's live activity snapshot for Central's `GatewayPulse`
/// without nesting the lobby and presence locks.
pub(crate) fn activity_snapshot(state: &Shared) -> central_api::gateway::GatewayActivity {
    let parts = lobby_activity_parts(&state.lobby.lock());
    activity_from_parts(&state.presence, &parts)
}

fn build_beat_request(
    pulse: bool,
    metadata: baylee_account::gateway::GatewayMetadata,
    activity: impl FnOnce() -> central_api::gateway::GatewayActivity,
) -> wire::Request {
    if pulse {
        wire::Request::GatewayPulse {
            metadata,
            activity: activity(),
        }
    } else {
        wire::Request::GatewayHeartbeat { metadata }
    }
}

/// Builds either `GatewayPulse` (default) or `GatewayHeartbeat` (when opted
/// out via `BAYLEE_CENTRAL_PULSE=0`) for periodic and immediate link beats.
pub(super) fn beat_request(
    state: &Shared,
    metadata: baylee_account::gateway::GatewayMetadata,
) -> wire::Request {
    build_beat_request(state.central.pulse_enabled(), metadata, || {
        activity_snapshot(state)
    })
}

/// At a socket's door: the state the socket watches from here on, for a
/// session that was just resolved. A Central session must already be in the
/// book; a local one comes in now, since only its sockets need it there.
pub(crate) fn watched(
    state: &Shared,
    session: &crate::store::Session,
) -> Result<Arc<crate::sessions::Live>, StatusCode> {
    let now = crate::sessions::now();
    if session.central {
        return state
            .sessions
            .get(&session.key, now)
            .ok_or(StatusCode::UNAUTHORIZED);
    }
    state
        .sessions
        .open_local(session.key.clone(), &session.account_id, now)
        .map_err(|crate::sessions::Full| StatusCode::SERVICE_UNAVAILABLE)
}

/// Whether a local session something still holds stands, as the database
/// says: `None` when the database could not say, which ends nothing.
async fn local_standing(state: &Shared, live: &crate::sessions::Live) -> Option<bool> {
    let account = live.account();
    if live.key() == crate::sessions::account_key(account).as_slice() {
        let linked = baylee_db::central::linked(&state.db, account).await.ok()?;
        return Some(!linked);
    }
    let session =
        crate::store::resolve_digest(&state.db, live.key().to_vec(), crate::auth::now_secs())
            .await
            .ok()?;
    Some(session.is_some_and(|session| {
        session.account_id == account && crate::moderation::admit(&session).is_ok()
    }))
}

/// Forgets what Central revoked that no token can still name.
pub(crate) fn sweep(state: &Shared) {
    if let Some(bridge) = state.central.get() {
        bridge.trust.sweep(crate::sessions::now());
    }
}

/// Asks the database about the local sessions sockets hold, away from any
/// frame. This keeps a guest's sliding lifetime moving while it plays, and
/// catches what ended without passing through this process's book. Sign-outs,
/// bans and deletions need no help from it: they end a session at once.
pub(crate) fn spawn_local_check(state: Shared) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(30));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            for live in state.sessions.local_in_use() {
                if local_standing(&state, &live).await == Some(false) {
                    state
                        .sessions
                        .end(live.key(), crate::sessions::Ended::Expired);
                }
            }
        }
    });
}

/// The session behind a bearer's digest or a stored key, as this gateway holds
/// it. A Central session is read from memory, with no word from Central: a
/// session that stands was signed in with a good token and has not been
/// revoked. Anything else is a local session, whose row says.
pub(crate) async fn resolve_digest(
    state: &Shared,
    digest: Vec<u8>,
) -> Result<Option<crate::store::Session>, StatusCode> {
    let now = crate::sessions::now();
    let central = state
        .sessions
        .by_bearer(&digest, now)
        .or_else(|| state.sessions.get(&digest, now).filter(|l| l.is_central()));
    let Some(live) = central else {
        return crate::store::resolve_digest(&state.db, digest, crate::auth::now_secs())
            .await
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE);
    };
    // An admin session works on the admin listener and at `/manage`, and
    // nowhere else.
    if live.signed().is_none_or(|signed| signed.admin) {
        return Ok(None);
    }
    let Some(account) = crate::store::account(&state.db, live.account())
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    else {
        return Ok(None);
    };
    Ok(Some(crate::store::Session {
        key: live.key().to_vec(),
        account_id: live.account().to_owned(),
        guest: account.guest,
        ban: account.ban_in_force(crate::auth::now_secs()).cloned(),
        must_change_password: account.must_change_password,
        terms: standing(state, &live),
        central: true,
    }))
}

/// Whether the account accepted this gateway's terms in force, as its token
/// said. Central's own are a condition of the token. None confirmed at
/// Central: nothing to accept yet, so nothing is enforced.
pub(crate) fn standing(state: &Shared, live: &crate::sessions::Live) -> crate::terms::Standing {
    let accepted = state.terms.confirmed().is_none_or(|terms| {
        let digest = crate::auth::hex_lower(&terms.digest);
        live.signed()
            .is_some_and(|signed| signed.accepted(&terms.version, &digest))
    });
    if accepted {
        crate::terms::Standing::Accepted
    } else {
        crate::terms::Standing::Gateway
    }
}

/// Publish the terms in force to Central until it confirms them; only then
/// can players accept them there, and only then does the gateway enforce
/// them. Every minute, and at once after an admin published a version.
pub(crate) fn spawn_terms_publisher(state: Shared) {
    // a token pasted later links the gateway then, so the loop runs anyway
    tokio::spawn(async move {
        loop {
            publish_terms(&state).await;
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });
}

/// One attempt; `true` when Central holds the terms in force (or there are
/// none, or no Central to hold them).
pub(crate) async fn publish_terms(state: &Shared) -> bool {
    let Some(terms) = state.terms.current() else {
        return true;
    };
    if state.terms.confirmed().is_some() {
        return true;
    }
    let Some(bridge) = state.central.get() else {
        return true;
    };
    let request = wire::Request::PublishGatewayTerms {
        version: terms.version.clone(),
        texts: terms.central_texts(),
    };
    match bridge.exchange(request).await {
        Ok(wire::Response::TermsPublished { digest }) if digest == terms.digest => {
            state.terms.confirm(&terms.central_version());
            tracing::info!(version = %terms.version, "terms of use published to Baylee Central");
            true
        }
        Err(StatusCode::CONFLICT) => {
            tracing::error!(
                version = %terms.version,
                "Baylee Central holds another text under this terms version; publish the \
                 changed terms under a new version"
            );
            false
        }
        Ok(_) => {
            tracing::error!("Baylee Central answered publishing the terms with something else");
            false
        }
        Err(status) => {
            tracing::warn!(%status, "publishing the terms of use to Baylee Central failed; retrying");
            false
        }
    }
}

/// Gateway administration accepts only an `admin` session. Central revokes it
/// when the account stops being an admin here. The audit actor comes from its
/// token, never a client-supplied name.
pub(crate) async fn admin_actor(
    state: &Shared,
    bearer: &str,
) -> Result<Option<String>, StatusCode> {
    // The official gateway is administered from the client alone
    // (`manage.rs`): its console on this machine knows no Central session.
    if state.central.get().is_none_or(|bridge| bridge.legacy) {
        return Ok(None);
    }
    let digest = crate::auth::token_digest(bearer);
    let Some(live) = state.sessions.by_bearer(&digest, crate::sessions::now()) else {
        return Ok(None);
    };
    Ok(administrator(state, live).await?.map(|admin| admin.central))
}

/// A gateway administrator, as Central vouched for them.
#[derive(Clone)]
pub(crate) struct Administrator {
    /// Their `admin` session.
    pub(crate) live: Arc<crate::sessions::Live>,
    /// Their account at Central, which an audit line names.
    pub(crate) central: String,
}

/// Who administers this gateway with the session `live`: `None` for a session
/// that is no `admin` one, for an account that is gone, banned here or owes a
/// new password, and for a gateway without Central.
pub(crate) async fn administrator(
    state: &Shared,
    live: Arc<crate::sessions::Live>,
) -> Result<Option<Administrator>, StatusCode> {
    let Some(central) = live
        .signed()
        .filter(|signed| signed.admin)
        .map(|signed| signed.central)
    else {
        return Ok(None);
    };
    if !state.central.is_some() {
        return Ok(None);
    }
    let account = crate::store::account(&state.db, live.account())
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let Some(account) = account else {
        return Ok(None);
    };
    if account.ban_in_force(crate::auth::now_secs()).is_some() || account.must_change_password {
        return Ok(None);
    }
    Ok(Some(Administrator {
        live,
        central: uuid::Uuid::from_bytes(central).to_string(),
    }))
}

/// Whether `account` administers or owns this gateway. Only Baylee Central knows:
/// the gateway sees an administrator while they are signed in as one and keeps no
/// list. Without its word nobody is banned, so an account that has none at
/// Central is the only one answered for here.
pub(crate) async fn administers(
    state: &Shared,
    account: &str,
) -> Result<bool, crate::admin::Refusal> {
    let silent = || {
        crate::err(
            StatusCode::SERVICE_UNAVAILABLE,
            "Baylee Central did not say whether this account administers this gateway",
        )
    };
    let central = baylee_db::central::central_id_of(&state.db, account)
        .await
        .map_err(|e| crate::admin::db_failed(&e))?;
    let Some(central) = central else {
        return Ok(false);
    };
    let request = wire::Request::GatewayAdministrator {
        account: central.into_bytes(),
    };
    let bridge = state.central.get().ok_or_else(silent)?;
    match bridge.exchange(request).await {
        Ok(wire::Response::GatewayAdministrator { administers }) => Ok(administers),
        _ => Err(silent()),
    }
}

/// Bind a seat capability to the session which authorized its creation: a
/// Central session's key, or nothing for a local one, whose chair stands on
/// the account (`routes::seat_socket::account_capability`).
pub(crate) fn seat_binding(
    state: &Shared,
    headers: &axum::http::HeaderMap,
) -> Result<Option<Vec<u8>>, (StatusCode, axum::Json<crate::ErrorBody>)> {
    let bearer = crate::bearer_token(headers)
        .ok_or_else(|| crate::err(StatusCode::UNAUTHORIZED, "missing session"))?;
    let digest = crate::auth::token_digest(bearer);
    Ok(state
        .sessions
        .by_bearer(&digest, crate::sessions::now())
        .map(|live| live.key().to_vec()))
}

/// Drain in-flight account requests while an admission fixes a legacy account's
/// link: `central::routes` takes this barrier exclusively for that and nothing
/// else, since nothing else has requests to drain.
pub(crate) async fn barrier(State(state): State<Shared>, request: Request, next: Next) -> Response {
    if !state.central.is_some() {
        return next.run(request).await;
    }
    let Ok(_guard) =
        tokio::time::timeout(Duration::from_secs(5), state.central_barrier.read()).await
    else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Central whose assistant answers every page with `status` and `body`,
    /// once it has seen the question it was promised.
    async fn assistant(token: &Token, status: u16, body: String) -> Endpoint {
        use axum::http::StatusCode;
        let expected = token.bearer().as_str().to_owned();
        let app = axum::Router::new().route(
            "/v1/assistant/ban-list",
            axum::routing::post(
                move |headers: axum::http::HeaderMap,
                      question: axum::Json<baylee_banlists::ask::Question>| async move {
                    assert_eq!(headers["authorization"], expected.as_str());
                    assert_eq!(headers["baylee-central-protocol"], "3");
                    assert_eq!(question.text, "# Ban list\n- Mind Stone\n");
                    let status = StatusCode::from_u16(status).unwrap();
                    (status, [("content-type", "application/json")], body)
                },
            ),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move { axum::serve(listener, app).await });
        Endpoint::development(&format!("http://127.0.0.1:{port}")).unwrap()
    }

    /// The assistant's answer is read as it was agreed, and everything else
    /// Central can say is a sentence for the administrators.
    #[tokio::test]
    async fn the_assistant_is_asked_about_a_ban_list_by_the_official_gateway_alone() {
        use baylee_banlists::ask::{Answer, Question, Unreadable};
        let question = Question {
            format: "highlander".into(),
            source: "https://example.com/".into(),
            read: "2026-12-26".into(),
            text: "# Ban list\n- Mind Stone\n".into(),
        };
        let long = format!("{{\"unreadable\":\"unsure\"{}}}", " ".repeat(17_000));
        for (status, body, said) in [
            (200, r#"{"unreadable":"no_list"}"#, Ok(Unreadable::NoList)),
            (404, "{}", Err("the assistant did not read it: ")),
            (429, "{}", Err("the assistant did not read it: ")),
            (
                200,
                r#"{"unreadable":"bored"}"#,
                Err("the assistant did not read it: "),
            ),
            (200, long.as_str(), Err("the assistant did not read it: ")),
        ] {
            let token = Token::generate().unwrap();
            let endpoint = assistant(&token, status, body.to_owned()).await;
            let bridge = Bridge::for_test(endpoint, token, true);
            match (bridge.read_ban_list(&question).await, said) {
                (Ok(answer), Ok(why)) => assert_eq!(answer, Answer::Unreadable(why)),
                (Err(why), Err(start)) => assert!(why.starts_with(start), "{why}"),
                (answer, _) => panic!("{status}: {answer:?}"),
            }
        }
        let nowhere = Endpoint::development("http://127.0.0.1:9").unwrap();
        let bridge = Bridge::for_test(nowhere, Token::generate().unwrap(), false);
        let refused = bridge.read_ban_list(&question).await.unwrap_err();
        assert!(refused.contains("official"), "{refused}");
    }

    /// Only a Central that could not be reached counts as unreached: one that
    /// refuses or answers nonsense was, and its answer ends it.
    #[tokio::test]
    async fn an_answer_of_any_kind_is_central_reached() {
        use central_api::ranked::HostRequest;
        const LATELY: Duration = Duration::from_secs(15);
        let held = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = held.local_addr().unwrap();
        drop(held);
        for status in [200, 401, 409, 503] {
            let endpoint = Endpoint::development(&format!("http://{at}")).unwrap();
            let bridge = Bridge::for_test(endpoint, Token::generate().unwrap(), true);
            assert!(!bridge.unreached(LATELY), "nothing was sent yet");
            let ready = || bridge.ranked(HostRequest::Ready { capacity: 0 });
            assert_eq!(ready().await.err(), Some(StatusCode::SERVICE_UNAVAILABLE));
            assert!(bridge.unreached(LATELY));
            assert!(!bridge.unreached(Duration::ZERO), "nor for good");
            let status = StatusCode::from_u16(status).unwrap();
            let listener = tokio::net::TcpListener::bind(at).await.unwrap();
            let app = axum::Router::new().fallback(move || async move { status });
            let central = tokio::spawn(async move { axum::serve(listener, app).await });
            assert!(ready().await.is_err());
            assert!(!bridge.unreached(LATELY), "{status}");
            central.abort();
            let _ = central.await;
        }
    }

    fn registered() -> Settings {
        Settings {
            endpoint: "live".into(),
            bridge: None,
            origin: Some("https://gateway.example".into()),
            credential: Some(Token::generate().unwrap()),
            heartbeat: Some(Token::generate().unwrap()),
            metadata: Some(baylee_account::gateway::GatewayMetadata {
                name: "Synthetic gateway".into(),
                version: "ignored".into(),
                website: "https://gateway.example/".into(),
            }),
        }
    }

    #[test]
    fn gateway_credentials_are_separate_and_configuration_cannot_escalate_to_migration() {
        let endpoint = Endpoint::live();
        let (credential, heartbeat, metadata, legacy) = registered().validate(&endpoint).unwrap();
        assert!(!legacy);
        assert_ne!(credential.digest(), heartbeat.unwrap().digest());
        assert_eq!(metadata.unwrap().version, env!("CARGO_PKG_VERSION"));
        let mut ambiguous = registered();
        ambiguous.bridge = Some(Token::generate().unwrap());
        assert!(ambiguous.validate(&endpoint).is_err());
        let mut reused = registered();
        reused.heartbeat = Some(Token::from_secret_bytes(
            reused.credential.as_ref().unwrap().to_secret_bytes(),
        ));
        assert!(reused.validate(&endpoint).is_err());
        let mut wrong_origin = registered();
        wrong_origin.origin = Some("https://other.example".into());
        assert!(wrong_origin.validate(&endpoint).is_err());
        let wrong_bridge = Settings {
            endpoint: "live".into(),
            bridge: Some(Token::generate().unwrap()),
            origin: Some("https://gateway.example".into()),
            credential: None,
            heartbeat: None,
            metadata: None,
        };
        assert!(wrong_bridge.validate(&endpoint).is_err());
    }

    fn official(website: &str) -> Settings {
        Settings {
            endpoint: "live".into(),
            bridge: Some(Token::generate().unwrap()),
            origin: None,
            credential: None,
            heartbeat: None,
            metadata: Some(baylee_account::gateway::GatewayMetadata {
                name: "Synthetic official gateway".into(),
                version: "ignored".into(),
                website: website.into(),
            }),
        }
    }

    /// The bridge is the official gateway's of its own deployment: staging's takes
    /// staging's name, and neither takes the other's. What it trusts as its own page
    /// and as a token's audience is the same list.
    #[test]
    fn a_bridge_is_the_official_gateways_of_its_own_deployment_alone() {
        use central_api::Deployment;
        for (own, other) in [
            (Deployment::Live, Deployment::Staging),
            (Deployment::Staging, Deployment::Live),
        ] {
            let here = Endpoint::from(own);
            let named = |deployment: Deployment| {
                let mut settings = official(&format!("{}/", deployment.gateway()));
                settings.origin = Some(deployment.gateway().into());
                settings
            };
            assert!(named(own).validate(&here).is_ok(), "{own:?}");
            assert!(named(other).validate(&here).is_err(), "{own:?}");
            let website = official(&format!("{}/", other.gateway()));
            assert!(website.validate(&here).is_err(), "{own:?}");
            let trust = trust::Trust::new(here.origin().to_owned(), here.official_origins());
            assert!(trust.is_own(own.gateway()), "{own:?}");
            for name in [other.gateway(), other.play(), own.play()] {
                assert!(!trust.is_own(name), "{own:?} takes {name}");
            }
            let mut registered = registered();
            registered.origin = Some(other.play().into());
            registered.metadata.as_mut().unwrap().website = format!("{}/", other.play());
            assert!(registered.validate(&here).is_err(), "{own:?}");
        }
    }

    /// The official gateway's bridge may carry its directory entry, on the
    /// bridge's origin; never a registered gateway's credentials.
    #[test]
    fn the_bridge_takes_metadata_on_its_own_origin_and_no_registered_credential() {
        use central_api::{LEGACY_ORIGIN, OFFICIAL_ORIGIN};
        let live = Endpoint::live();
        let (_, heartbeat, metadata, legacy) = official(&format!("{OFFICIAL_ORIGIN}/"))
            .validate(&live)
            .unwrap();
        assert!(legacy);
        assert!(
            heartbeat.is_none(),
            "the bridge beats with its own credential"
        );
        let metadata = metadata.unwrap();
        assert_eq!(metadata.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(metadata.website, format!("{OFFICIAL_ORIGIN}/"));
        // A bridge file from before the move: its website on the old host.
        assert!(
            official(&format!("{LEGACY_ORIGIN}/"))
                .validate(&live)
                .is_ok()
        );
        // Named, the origin is either of the official gateway's, and the
        // website lies on that one.
        for origin in [OFFICIAL_ORIGIN, LEGACY_ORIGIN] {
            let mut named = official(&format!("{origin}/status"));
            named.origin = Some(origin.into());
            assert!(named.validate(&live).is_ok(), "{origin}");
        }
        let mut astray = official(&format!("{LEGACY_ORIGIN}/"));
        astray.origin = Some(OFFICIAL_ORIGIN.into());
        assert!(astray.validate(&live).is_err());
        let mut foreign = official("https://gateway.example/");
        foreign.origin = Some("https://gateway.example".into());
        assert!(foreign.validate(&live).is_err());
        // Without metadata the bridge is as before: no heartbeat at all.
        let mut plain = official(&format!("{OFFICIAL_ORIGIN}/"));
        plain.metadata = None;
        let (_, _, metadata, legacy) = plain.validate(&live).unwrap();
        assert!(legacy && metadata.is_none());
        // A website elsewhere, or a registered gateway's credentials beside the bridge.
        assert!(
            official("https://gateway.example/")
                .validate(&live)
                .is_err()
        );
        let mut with_credential = official(&format!("{OFFICIAL_ORIGIN}/"));
        with_credential.credential = Some(Token::generate().unwrap());
        assert!(with_credential.validate(&live).is_err());
        let mut with_heartbeat = official(&format!("{OFFICIAL_ORIGIN}/"));
        with_heartbeat.heartbeat = Some(Token::generate().unwrap());
        assert!(with_heartbeat.validate(&live).is_err());
        // In development the bridge's origin is the configured one: metadata
        // without it is refused, and metadata must lie on it.
        let development = Endpoint::development("http://127.0.0.1:9").unwrap();
        assert!(
            official("http://127.0.0.1:45125/")
                .validate(&development)
                .is_err()
        );
        let mut local = official("http://127.0.0.1:45125/");
        local.origin = Some("http://127.0.0.1:45125".into());
        assert!(local.validate(&development).unwrap().2.is_some());
        let mut foreign = official("http://127.0.0.1:45126/");
        foreign.origin = Some("http://127.0.0.1:45125".into());
        assert!(foreign.validate(&development).is_err());
    }

    #[test]
    fn activity_clamps_to_most_and_keeps_playing_at_most_players() {
        use central_api::gateway::GatewayActivity;

        let clamped = clamp_activity(2, 7, 150_000, usize::MAX);
        assert_eq!(
            clamped,
            GatewayActivity {
                players: 2,
                playing: 2,
                tables: GatewayActivity::MOST,
                games: GatewayActivity::MOST,
            }
        );
        clamped.validate().expect("clamped activity must validate");

        let saturated = clamp_activity(usize::MAX, usize::MAX, 0, 1);
        assert_eq!(
            saturated,
            GatewayActivity {
                players: GatewayActivity::MOST,
                playing: GatewayActivity::MOST,
                tables: 0,
                games: 1,
            }
        );
        saturated
            .validate()
            .expect("saturated activity must validate");

        let zero_players = clamp_activity(0, 4, 3, 2);
        assert_eq!(zero_players.players, 0);
        assert_eq!(zero_players.playing, 0);
        zero_players
            .validate()
            .expect("zero-player clamped activity must validate");
    }

    #[test]
    fn activity_snapshot_counts_online_playing_public_tables_and_running_games() {
        use crate::lobby::{Delegate, Lobby, LobbyGame, LobbySeat, LobbyState};
        use crate::presence::Presence;

        let mut lobby = Lobby::default();

        // Running game with: alice (connected), bob (bridged via delegate),
        // carol (disconnected human).
        let mut running = LobbyGame::blank("running-1".into(), 0);
        running.state = LobbyState::Playing;
        let mut s0 = LobbySeat::open(0);
        s0.account_id = Some("alice".into());
        let mut s1 = LobbySeat::open(1);
        s1.delegate = Some(Delegate {
            mcp: false,
            by: "bob".into(),
            name: "LLM-bot".into(),
            ready: true,
            reported: false,
        });
        let mut s2 = LobbySeat::open(2);
        s2.account_id = Some("carol".into());
        running.seats = vec![s0, s1, s2];
        lobby.games.insert(running.id.clone(), running);

        // Public waiting table -> counted in `tables`.
        let public_waiting = LobbyGame::blank("waiting-public".into(), 0);
        lobby
            .games
            .insert(public_waiting.id.clone(), public_waiting);

        // Private challenge waiting table -> excluded from public `tables`.
        let mut challenge_waiting = LobbyGame::blank("waiting-challenge".into(), 0);
        challenge_waiting.challenge = Some([9; 16]);
        lobby
            .games
            .insert(challenge_waiting.id.clone(), challenge_waiting);

        // Finished game -> excluded from both `tables` and `games`.
        let mut finished = LobbyGame::blank("over-1".into(), 0);
        finished.state = LobbyState::Over;
        lobby.games.insert(finished.id.clone(), finished);

        // Presence: alice (in running game) and dave (in lobby); carol is disconnected;
        // bob is counted via seat bridge even without a direct presence socket.
        let presence = Presence::default();
        let _alice = presence.enter("alice");
        let _dave = presence.enter("dave");

        let activity = activity_from_parts(&presence, &lobby_activity_parts(&lobby));
        assert_eq!(
            activity,
            central_api::gateway::GatewayActivity {
                players: 3, // alice + dave (presence) + bob (bridged)
                playing: 2, // alice + bob (carol is disconnected)
                tables: 1,  // only waiting-public
                games: 1,   // only running-1
            }
        );
        activity.validate().expect("snapshot must validate");
    }

    /// A ranked chair sits under a pseudonym of its own (`ranked/<alias>`),
    /// one per match: an AI account in several duels holds one in each, and
    /// a person in one is here under their own account too. The activity
    /// counts people once: no ranked chair as a player, a person's chair as
    /// someone playing, an AI's chair not at all (04.12.2026: the website's
    /// strip read 17 online and 16 in a game while one person was there and
    /// eight AI duels ran).
    #[test]
    fn activity_counts_people_and_no_ranked_chair_as_a_player() {
        use crate::lobby::{Lobby, LobbyGame, LobbySeat, LobbyState};
        use crate::presence::Presence;

        let duel = |id: &str, seats: [&str; 2], ai_seats: u8| {
            let mut game = LobbyGame::blank(id.into(), 0);
            game.state = LobbyState::Playing;
            game.seats = seats
                .iter()
                .enumerate()
                .map(|(at, account)| {
                    let mut seat = LobbySeat::open(at);
                    seat.account_id = Some((*account).into());
                    seat
                })
                .collect();
            let mut binding = crate::ranked::Binding::single_host(uuid::Uuid::now_v7());
            binding.ai_seats = ai_seats;
            game.ranked = Some(binding);
            game
        };
        let mut lobby = Lobby::default();
        for game in [
            duel("ai-ai", ["ranked/a1", "ranked/a2"], 0b11),
            duel("person-ai", ["ranked/p1", "ranked/a3"], 0b10),
            duel("ai-person", ["ranked/a4", "ranked/p2"], 0b01),
            // Central named no AI seat: two people, or it did not answer.
            duel("people", ["ranked/u1", "ranked/u2"], 0),
        ] {
            lobby.games.insert(game.id.clone(), game);
        }
        let chairs = lobby.ranked_chairs();
        assert_eq!(chairs.len(), 8);
        assert_eq!(
            chairs
                .iter()
                .filter(|&(_, &ai)| ai)
                .map(|(chair, _)| chair.as_str())
                .collect::<Vec<_>>(),
            ["ranked/a1", "ranked/a2", "ranked/a3", "ranked/a4"]
        );

        // Every chair's socket is open but u2's, which dropped; the people
        // behind p1, p2, u1 and u2 are here under their own accounts, and
        // dora is in the lobby without a game.
        let presence = Presence::default();
        let _held: Vec<_> = [
            "ranked/a1",
            "ranked/a2",
            "ranked/a3",
            "ranked/a4",
            "ranked/p1",
            "ranked/p2",
            "ranked/u1",
            "vesper",
            "petra",
            "ute",
            "uwe",
            "dora",
        ]
        .into_iter()
        .map(|account| presence.enter(account))
        .collect();

        let activity = activity_from_parts(&presence, &lobby_activity_parts(&lobby));
        assert_eq!(
            activity,
            central_api::gateway::GatewayActivity {
                players: 5, // vesper, petra, ute, uwe, dora
                playing: 3, // the chairs p1, p2 and u1
                tables: 0,
                games: 4,
            }
        );
        activity.validate().expect("snapshot must validate");
    }

    /// Only AI duels running and one person in the lobby: one player, none
    /// playing, however many chairs the AIs hold.
    #[test]
    fn ai_duels_alone_make_no_players() {
        use crate::lobby::{Lobby, LobbyGame, LobbySeat, LobbyState};
        use crate::presence::Presence;

        let mut lobby = Lobby::default();
        let presence = Presence::default();
        let mut held = vec![presence.enter("vesper")];
        for duel in 0..8 {
            let mut game = LobbyGame::blank(format!("duel-{duel}"), 0);
            game.state = LobbyState::Playing;
            game.seats = (0..2)
                .map(|at| {
                    let mut seat = LobbySeat::open(at);
                    let chair = format!("ranked/{duel}-{at}");
                    held.push(presence.enter(&chair));
                    seat.account_id = Some(chair);
                    seat
                })
                .collect();
            let mut binding = crate::ranked::Binding::single_host(uuid::Uuid::now_v7());
            binding.ai_seats = 0b11;
            game.ranked = Some(binding);
            lobby.games.insert(game.id.clone(), game);
        }
        let activity = activity_from_parts(&presence, &lobby_activity_parts(&lobby));
        assert_eq!(
            activity,
            central_api::gateway::GatewayActivity {
                players: 1,
                playing: 0,
                tables: 0,
                games: 8,
            }
        );
    }

    #[test]
    fn pulse_opt_out_and_heartbeat_credential_routing() {
        assert!(pulse_enabled(None));
        assert!(pulse_enabled(Some("1")));
        assert!(pulse_enabled(Some("true")));
        assert!(!pulse_enabled(Some("0")));
        assert!(!pulse_enabled(Some(" false ")));
        assert!(!pulse_enabled(Some("OFF")));
        assert!(!pulse_enabled(Some("No")));

        let metadata = baylee_account::gateway::GatewayMetadata {
            name: "Synthetic".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            website: "https://gateway.example/".into(),
        };
        let sample = central_api::gateway::GatewayActivity {
            players: 4,
            playing: 2,
            tables: 1,
            games: 1,
        };
        let pulse = build_beat_request(true, metadata.clone(), || sample);
        assert!(matches!(
            &pulse,
            wire::Request::GatewayPulse { activity, .. } if *activity == sample
        ));
        assert!(uses_heartbeat_credential(&pulse, false));
        assert!(!uses_heartbeat_credential(&pulse, true));

        let plain = build_beat_request(false, metadata, || unreachable!("pulse disabled"));
        assert!(matches!(&plain, wire::Request::GatewayHeartbeat { .. }));
        assert!(uses_heartbeat_credential(&plain, false));
        assert!(!uses_heartbeat_credential(&plain, true));
    }
}
