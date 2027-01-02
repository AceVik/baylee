//! Calls of Baylee Central's accounts whose two ends do not reach each other,
//! passed on by this gateway (`docs/architecture.md` §"Calls"). Central says who
//! has a place, with a ticket checked here; what is passed on, and its limits,
//! are `central_call_relay`'s. Nothing of a call is stored or logged, and no
//! account of this gateway is asked for.
//!
//! It needs nothing set up. The datagrams go over UDP on the gateway's own port
//! number, where that can be reached, and else through a WebSocket that is a
//! route of the gateway like any other.
#![forbid(unsafe_code)]

use super::{
    Bridge, Shared, routes,
    trust::{Refused, Trust},
};
use crate::{
    auth::RateLimiter,
    connection::players,
    sessions,
    settings::{Limit, Switch},
};
use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{ConnectInfo, DefaultBodyLimit, Request, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use baylee_account::wire;
use baylee_metered::Pace;
use central_api::{
    Error,
    call::relay::{Ask, Place, RATE},
};
use central_call_relay::{MOST_ROOMS, PACKETS, Relay, Running, Setting, Sums};
use parking_lot::RwLock;
use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

/// The most calls at once an administrator may allow.
#[expect(clippy::cast_possible_truncation, reason = "it is a hundred")]
pub(crate) const MOST: u32 = MOST_ROOMS as u32;
/// How many there may be where nobody said.
pub(crate) const USUAL: u32 = 8;

/// The operator's word for where UDP is received: unset for the addresses this
/// machine has, `off`, or addresses.
const UDP: &str = "BAYLEE_CALL_RELAY_UDP";
/// Where clients reach those, if it is not the same port of the gateway's own
/// host.
const UDP_PUBLIC: &str = "BAYLEE_CALL_RELAY_UDP_PUBLIC";

/// How often the places are looked through for what ended.
const TEND: Duration = Duration::from_secs(1);
/// How often it is looked which addresses this machine has.
const LOOK: Duration = Duration::from_mins(1);

/// The tickets one address may have checked in a minute. A call asks for a
/// place at its start, every few minutes and when its way is lost.
const ASKS_A_MINUTE: usize = 60;
/// The longest [`Ask`]: a ticket and little more.
const LONGEST_ASK: usize = 4096;

/// What a side may send, with room for the headers of its frames. Who sends
/// more is read later; the relay drops what is above its own limit.
const SIDE: Pace = Pace::new(1024, 2048);
const _: () = assert!(1024 * 1024 > RATE + PACKETS * 14);

/// What the operator said about UDP.
#[derive(Debug, Default)]
struct Udp {
    /// The addresses it is received at; `None` for those this machine has.
    at: Option<Vec<SocketAddr>>,
    /// Where clients reach them, if that is elsewhere.
    public: Vec<SocketAddr>,
}

impl Udp {
    fn from_env(var: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let raw = |name: &str| {
            let value = var(name).map(|value| value.trim().to_owned());
            value.filter(|value| !value.is_empty())
        };
        let addresses = |name: &str, value: &str| {
            let each = value.split(',').map(|one| {
                let why = || format!("{name}: {one:?} is no numeric address with a port");
                one.trim().parse::<SocketAddr>().map_err(|_| why())
            });
            each.collect::<Result<Vec<_>, _>>()
        };
        let at = match raw(UDP).as_deref() {
            None => None,
            Some("off") => Some(Vec::new()),
            Some(value) => Some(addresses(UDP, value)?),
        };
        let public = raw(UDP_PUBLIC).map_or(Ok(Vec::new()), |value| addresses(UDP_PUBLIC, &value));
        let udp = Self {
            at,
            public: public?,
        };
        // Each word is checked, also one that is of no use without the other.
        let said = Setting {
            listen: udp.at.clone().unwrap_or_default(),
            public: udp.public.clone(),
        };
        if said.valid() {
            Ok(udp)
        } else {
            Err(format!(
                "{UDP}, {UDP_PUBLIC}: at most four different addresses, each of one interface"
            ))
        }
    }

    /// Where UDP is received now, `here` being the addresses this machine has.
    fn setting(&self, here: impl FnOnce() -> Vec<SocketAddr>) -> Setting {
        let listen = self.at.clone().unwrap_or_else(here);
        let public = if listen.is_empty() {
            Vec::new()
        } else {
            self.public.clone()
        };
        Setting { listen, public }
    }
}

/// The addresses UDP is received at where nobody said: the one the gateway is
/// bound to, or those others reach this machine at if it is behind a proxy
/// here or on every interface. One `local`, in development, is on none but
/// loopback.
fn here(bind: IpAddr, port: u16, local: bool) -> Vec<SocketAddr> {
    if !bind.is_unspecified() && (local || !bind.is_loopback()) {
        return vec![SocketAddr::new(bind, port)];
    }
    if local {
        return vec![SocketAddr::from((Ipv4Addr::LOCALHOST, port))];
    }
    [outward(false), outward(true)]
        .into_iter()
        .flatten()
        .map(|ip| SocketAddr::new(ip, port))
        .collect()
}

/// The address this machine would send from to somebody far away. Nothing is
/// sent: the system only looks up the way.
fn outward(v6: bool) -> Option<IpAddr> {
    let (any, far) = if v6 {
        (
            IpAddr::from(Ipv6Addr::UNSPECIFIED),
            IpAddr::from([0x2001, 0xdb8, 0, 0, 0, 0, 0, 1]),
        )
    } else {
        (
            IpAddr::from(Ipv4Addr::UNSPECIFIED),
            IpAddr::from([192, 0, 2, 1]),
        )
    };
    let socket = UdpSocket::bind((any, 0)).ok()?;
    socket.connect((far, 9)).ok()?;
    let ip = socket.local_addr().ok()?.ip();
    let reached = match ip {
        IpAddr::V4(ip) => !ip.is_link_local(),
        IpAddr::V6(ip) => !ip.is_unicast_link_local() && ip.to_ipv4_mapped().is_none(),
    };
    (reached && !ip.is_unspecified() && !ip.is_loopback()).then_some(ip)
}

/// The calls passed on here.
pub(crate) struct Calls {
    relay: Arc<Relay>,
    udp: Udp,
    /// Its sockets, while the gateway passes calls on.
    running: RwLock<Option<(Setting, Running)>>,
    /// Whether Central was last told that it does.
    told: AtomicBool,
    /// Who had how many tickets checked.
    asks: RateLimiter,
}

impl Calls {
    /// Reads where the operator wants UDP.
    ///
    /// # Errors
    ///
    /// The sentence the gateway refuses to start with.
    pub(crate) fn from_env(var: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let relay = Relay::new(Instant::now()).map_err(|_| "the system gives no randomness")?;
        Ok(Self {
            relay: Arc::new(relay),
            udp: Udp::from_env(var)?,
            running: RwLock::default(),
            told: AtomicBool::new(false),
            asks: RateLimiter::new(Duration::from_mins(1), ASKS_A_MINUTE),
        })
    }

    /// What was passed on since the start, and how much room there is.
    pub(crate) fn sums(&self) -> Sums {
        self.relay.sums(Instant::now())
    }

    /// Passes on up to `rooms` calls from now on, or none any more, with its
    /// sockets at what `udp` says when it is `look`ed up again. Whether it
    /// began or stopped with this.
    async fn tend(&self, rooms: usize, look: Option<Setting>) -> bool {
        self.relay.allow(rooms);
        if rooms == 0 {
            let running = self.running.write().take();
            let Some((_, running)) = running else {
                return false;
            };
            running.stop().await;
            return true;
        }
        self.relay.tidy(Instant::now());
        let Some(setting) = look else { return false };
        let began = {
            let running = self.running.read();
            // No address at all is a network that is away for a moment.
            let stays =
                |(now, _): &(Setting, Running)| *now == setting || setting.listen.is_empty();
            if running.as_ref().is_some_and(stays) {
                return false;
            }
            running.is_none()
        };
        let before = self.running.write().take();
        if let Some((_, before)) = before {
            before.stop().await;
        }
        let running = Running::start(Arc::clone(&self.relay), setting.clone());
        let missing = setting.listen.len() - running.bound();
        if missing > 0 {
            tracing::warn!(
                missing,
                "calls: an address for UDP cannot be had; calls go through the tunnel meanwhile"
            );
        }
        *self.running.write() = Some((setting, running));
        began
    }

    /// Gives the side a checked ticket names its place. A revocation writes
    /// its `sid` down and then ends the place ([`Self::ended`]); this seats
    /// the side and then reads that list, so that one sees the other.
    fn seat(&self, trust: &Trust, ask: &Ask, now: (Instant, i64)) -> Result<Place, Turned> {
        let claims = trust.call_ticket(ask.ticket.expose(), now.1)?;
        let place = self.relay.redeem(&ask.ticket, &claims, ask.number, now)?;
        if trust.revoked(&claims.sid) {
            self.relay.ended(&[claims.sid()]);
            return Err(Refused::Revoked.into());
        }
        Ok(place)
    }

    /// Ends the places a revocation names, which has already written its
    /// `sid`s down.
    pub(super) fn ended(&self, sids: &[String]) {
        let sids: Vec<[u8; 16]> = sids
            .iter()
            .filter_map(|sid| uuid::Uuid::try_parse(sid).ok())
            .map(uuid::Uuid::into_bytes)
            .collect();
        self.relay.ended(&sids);
    }

    /// Ends every place, for it is not known whom a revocation named or Central
    /// is another one now. There is room again when the settings are looked at
    /// next ([`Self::tend`]).
    pub(super) fn end_all(&self) {
        self.relay.allow(0);
    }

    /// Tells Central how many calls this gateway passes on at once and for how
    /// many it has room, or once that it does no longer. A Central that does
    /// not know the word refuses it, and gives nobody a ticket.
    pub(super) async fn report(&self, bridge: &Bridge) {
        let sums = self.sums();
        let some = sums.allowed > 0;
        if !some && !self.told.load(Ordering::Relaxed) {
            return;
        }
        let number = |count| u32::try_from(count).unwrap_or(u32::MAX);
        let told = bridge.exchange(wire::Request::GatewayRelay {
            rooms: number(sums.allowed),
            free: number(sums.free()),
        });
        if told.await.is_ok() {
            self.told.store(some, Ordering::Relaxed);
        }
    }
}

/// Why a side gets no place.
#[derive(Debug, PartialEq, Eq)]
enum Turned {
    /// Its ticket was refused.
    Ticket(Refused),
    /// The relay has none for it.
    Relay(Error),
}

impl From<Refused> for Turned {
    fn from(why: Refused) -> Self {
        Self::Ticket(why)
    }
}

impl From<Error> for Turned {
    fn from(why: Error) -> Self {
        Self::Relay(why)
    }
}

impl Turned {
    const fn status(&self) -> StatusCode {
        match self {
            // Nothing can be said of any ticket yet, or no call is passed on.
            Self::Ticket(Refused::NotReady) | Self::Relay(Error::Unavailable | Error::Busy) => {
                StatusCode::SERVICE_UNAVAILABLE
            }
            Self::Ticket(_) | Self::Relay(_) => StatusCode::UNAUTHORIZED,
        }
    }
}

/// Runs for the life of the process, with what is set at the moment. `bind` and
/// `port` are the gateway's own.
pub(crate) fn spawn(state: Shared, bind: IpAddr, port: u16) {
    tokio::spawn(async move {
        let mut looked: Option<Instant> = None;
        loop {
            let bridge = state.central.get();
            let on = bridge.is_some() && state.settings.on(Switch::CallRelay);
            let rooms = if on {
                state.settings.most(Limit::RelayedCalls)
            } else {
                looked = None;
                0
            };
            let look = (on && looked.is_none_or(|last| last.elapsed() >= LOOK)).then(|| {
                looked = Some(Instant::now());
                let local = !state.central.endpoint().is_deployed();
                let setting = state.calls.udp.setting(|| here(bind, port, local));
                // What this machine says of itself is checked like the rest.
                if setting.valid() {
                    setting
                } else {
                    Setting::default()
                }
            });
            if state.calls.tend(rooms, look).await
                && let Some(bridge) = bridge
            {
                // Central hears of it now and not in half a minute.
                bridge.sync.notify_one();
            }
            tokio::time::sleep(TEND).await;
        }
    });
}

/// `POST /call/relay`: a place for one side of a call.
///
/// @route POST /call/relay
/// @scope public
/// @operation-id `call_place`
/// @summary A place at this gateway for one side of a call
/// @description For two accounts of Baylee Central who talk and whose clients do
/// not reach each other. Trades the ticket Central gave one of them, for this
/// gateway and that call alone, for a place at the relay here; the same ticket
/// gives the same place, and a later one with the place's `number` prolongs it.
/// The ticket is checked here, with no word from Central, and no account or
/// session of this gateway is needed. Nothing is kept of it: neither stored nor
/// logged. Answer and ticket may gain fields.
/// @tag Central
/// @security none
/// @body `$CallAsk`
/// @return 200: `$CallPlace` "The place"
/// @return 400: "The body asks for no place"
/// @return 401: "The ticket is not good here, or a later one was used"
/// @return 413: String text/plain "The body is over 4 KiB"
/// @return 429: "Too many from this address"
/// @return 503: "No Baylee Central is configured, this gateway has not caught up with it since it started, it passes no calls on, or it has no room"
async fn place(
    State(state): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    // Before a signature is checked, so a flood costs little.
    let ip = crate::rate_limit_ip(&state.trusted_proxies, addr.ip(), &headers);
    if !state.calls.asks.allow(&ip) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Ok(ask) = serde_json::from_slice::<Ask>(&body) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let bridge = match routes::bridge(&state) {
        Ok(bridge) => bridge,
        Err(status) => return status.into_response(),
    };
    let seat = || {
        let now = (Instant::now(), sessions::now());
        state.calls.seat(&bridge.trust, &ask, now)
    };
    let mut seated = seat();
    if seated == Err(Turned::Ticket(Refused::UnknownKey)) {
        bridge.refresh_keys(true).await;
        seated = seat();
    }
    match seated {
        Ok(place) => ([(header::CACHE_CONTROL, "no-store")], Json(place)).into_response(),
        Err(why) => why.status().into_response(),
    }
}

/// `GET /call/relay`: the datagrams of a call, for a network without UDP.
///
/// @route GET /call/relay
/// @scope public
/// @operation-id `call_tunnel`
/// @summary The WebSocket of a call, for networks without UDP
/// @description Carries the frames the relay's UDP port takes, one in each
/// binary message (baylee-central `central:docs/accounts/calls.md` §"The
/// relay"). It is opened with no credential; the first message proves the side
/// with the place it was given, within three seconds.
/// @tag Central
/// @security none
/// @return 101: "The WebSocket"
/// @return 400: "No WebSocket handshake, or one with a query or a credential"
/// @return 429: "Too many sockets from this address"
/// @return 503: "This gateway passes no calls on, or too many sockets are open"
async fn tunnel(State(state): State<Shared>, mut request: Request) -> Response {
    // Neither is asked for, and both would end up in a proxy's log.
    if request.uri().query().is_some() || request.headers().contains_key(header::AUTHORIZATION) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let running = state.calls.running.read();
    let Some((_, running)) = running.as_ref() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    running
        .dial::<_, Body>(&mut request)
        .unwrap_or_else(central_call_relay::Refusal::response)
}

/// The relay's two doors, outside the migration barrier: no account of this
/// gateway has to do with them.
///
/// @openapi document
/// ```yaml
/// components:
///   schemas:
///     CallAsk:
///       type: object
///       properties:
///         ticket:
///           type: string
///           description: 'What Baylee Central signed for this side of the call and this gateway: an EdDSA JWT, at most 2 KiB. It is also what the side proves its frames with.'
///         number:
///           type: integer
///           format: int64
///           minimum: 0
///           description: 'The place the side has here, to prolong it with a later ticket.'
///       required: [ticket]
///     CallPlace:
///       type: object
///       description: 'A side''s place at the relay, for one call.'
///       properties:
///         number:
///           type: integer
///           format: int64
///           minimum: 0
///           description: 'What stands in each of its frames. No secret.'
///         port:
///           type: integer
///           minimum: 1
///           maximum: 65535
///           description: 'The UDP port at this gateway''s own host; left out where it has none there.'
///         udp:
///           type: array
///           maxItems: 4
///           items:
///             type: string
///           description: 'Its UDP addresses with their ports, where they are not at this gateway''s own host; else left out.'
///         seconds:
///           type: integer
///           description: 'The place ends after so many, unless it is prolonged.'
///         join_seconds:
///           type: integer
///           description: 'It is given up unless the side says hello within so many.'
///       required: [number, seconds, join_seconds]
/// ```
pub(crate) fn routes(state: &Shared) -> Router<Shared> {
    let tunnel = Router::new().route("/call/relay", get(tunnel));
    let place = Router::new()
        .route("/call/relay", post(place))
        .layer(DefaultBodyLimit::max(LONGEST_ASK));
    players(&state.player_sockets, SIDE, tunnel).merge(place)
}

#[cfg(test)]
mod tests;
