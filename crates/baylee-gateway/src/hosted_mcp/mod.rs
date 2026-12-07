//! Public access to one Gateway-managed, privately listening seat worker.
mod proxy;
mod worker;

#[cfg(test)]
mod tests;

use crate::{ErrorBody, Shared, auth, chair, err};
use axum::{
    Json, Router,
    body::to_bytes,
    extract::{ConnectInfo, Path, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse as _, Response},
    routing::post,
};
use baylee_mcp::http::BearerDigest;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    path::PathBuf,
    sync::Arc,
    time::Duration,
};
use tokio::{
    sync::{Semaphore, oneshot},
    time::Instant,
};
use url::{Position, Url};
use uuid::Uuid;
use zeroize::Zeroizing;

const MAX_WORKERS: usize = 16;
const MAX_ACTIVE_REQUESTS: usize = 32;
const WORKER_LIFETIME: Duration = Duration::from_hours(4);
const START_DEADLINE: Duration = Duration::from_secs(8);
const MAX_BOOT_REQUEST: usize = 512;
const BODY_DEADLINE: Duration = Duration::from_secs(5);

pub(crate) struct Hosted {
    executable: PathBuf,
    public: Url,
    upstream: SocketAddr,
    capacity: Arc<Semaphore>,
    requests: Semaphore,
    workers: Mutex<BTreeMap<Uuid, Arc<proxy::Lease>>>,
    client: proxy::Client,
}

impl Hosted {
    pub(crate) fn configured(
        executable: Option<OsString>,
        public: Option<&str>,
        socket: SocketAddr,
    ) -> Result<Option<Arc<Self>>, &'static str> {
        let Some(executable) = executable else {
            return Ok(None);
        };
        let executable = PathBuf::from(executable);
        if !executable.is_absolute() || !executable.is_file() {
            return Err("BAYLEE_MCP_SEAT_HOST must name an installed worker by absolute path");
        }
        let upstream_ip = match socket.ip() {
            IpAddr::V4(ip) if ip.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
            IpAddr::V6(ip) if ip.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
            ip if ip.is_loopback() => ip,
            _ => return Err("the Gateway must accept loopback connections from its workers"),
        };
        let mut public = public
            .and_then(|url| Url::parse(url).ok())
            .filter(|url| {
                url.has_host()
                    && url.username().is_empty()
                    && url.password().is_none()
                    && url.path() == "/"
                    && url.query().is_none()
                    && url.fragment().is_none()
            })
            .ok_or("BAYLEE_PUBLIC_URL must name the Gateway's external origin")?;
        match public.scheme() {
            "https" if public.port() != Some(0) => {}
            "http"
                if socket.ip().is_loopback()
                    && public.host_str().is_some_and(|host| {
                        host.trim_matches(['[', ']'])
                            .parse::<IpAddr>()
                            .is_ok_and(|ip| ip.is_loopback())
                    }) =>
            {
                if public.port() == Some(0) {
                    public
                        .set_port(Some(socket.port()))
                        .map_err(|()| "invalid loopback port")?;
                }
            }
            _ => {
                return Err(
                    "hosted seats need HTTPS, or a numeric loopback origin for development",
                );
            }
        }
        Ok(Some(Arc::new(Self {
            executable,
            public,
            upstream: SocketAddr::new(upstream_ip, socket.port()),
            capacity: Arc::new(Semaphore::new(MAX_WORKERS)),
            requests: Semaphore::new(MAX_ACTIVE_REQUESTS),
            workers: Mutex::default(),
            client: proxy::client(),
        })))
    }

    pub(crate) fn capacity(&self) -> (usize, usize) {
        (self.workers.lock().len(), MAX_WORKERS)
    }

    fn public_path(&self, path: &str) -> String {
        let mut url = self.public.clone();
        url.set_path(path);
        url.into()
    }

    fn addressed(&self, request: &Request) -> bool {
        let header = request.headers();
        let authority = &self.public[Position::BeforeHost..Position::AfterPort];
        let mut hosts = header.get_all(header::HOST).iter();
        let host = hosts.next();
        let target = request.uri().authority();
        let matches_host = |host: &str| host.eq_ignore_ascii_case(authority);
        request
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .is_some_and(|ConnectInfo(peer)| peer.ip().is_loopback())
            && (host.is_some() || target.is_some())
            && host.is_none_or(|value| value.to_str().is_ok_and(matches_host))
            && target.is_none_or(|value| matches_host(value.as_str()))
            && hosts.next().is_none()
            && !header.contains_key(header::ORIGIN)
            && !header.contains_key(header::COOKIE)
            && !header.contains_key("sec-fetch-site")
            && !header.contains_key("sec-fetch-mode")
            && request.uri().query().is_none()
    }
}

pub(crate) fn routes() -> Router<Shared> {
    Router::new()
        .route(
            "/lobby/games/{id}/chairs/{seat}/mcp/hosted",
            post(provision).delete(revoke),
        )
        .route("/mcp/seat/{allocation}/enroll", post(enroll))
        .route("/mcp/seat/{allocation}", post(tools))
        .layer(axum::middleware::map_response(crate::admin::never_stored))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Setup {
    #[serde(default)]
    forward_reports: bool,
}

/// A room host's one-time invitation for an external MCP client.
/// @description The two public endpoints and the secret for the enrollment POST.
/// @openapi
#[derive(Serialize)]
pub(crate) struct Invitation {
    /// @description The assigned seat's MCP endpoint.
    mcp_url: String,
    /// @description The endpoint where the client spends the enrollment secret.
    enrollment_url: String,
    /// @description Present as a bearer at the enrollment endpoint.
    enrollment_token: String,
    /// @description The enrollment expires within this many seconds.
    enroll_within_secs: u64,
}

type Refusal = (StatusCode, Json<ErrorBody>);

struct Launched {
    lease: Arc<proxy::Lease>,
    invitation: Option<Invitation>,
}

impl Launched {
    fn into_invitation(mut self) -> Invitation {
        self.invitation
            .take()
            .expect("a launch carries an invitation")
    }
}

impl Drop for Launched {
    fn drop(&mut self) {
        if self.invitation.is_some() {
            self.lease.revoke();
        }
    }
}

async fn account_barrier(
    state: &Shared,
) -> Result<Option<tokio::sync::RwLockReadGuard<'_, ()>>, Refusal> {
    if state.central.is_some() {
        tokio::time::timeout(BODY_DEADLINE, state.central_barrier.read())
            .await
            .map(Some)
            .map_err(|_| {
                err(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "the account service is busy",
                )
            })
    } else {
        Ok(None)
    }
}

/// @route POST /lobby/games/{id}/chairs/{seat}/mcp/hosted
/// @scope public
/// @operation-id `host_mcp_chair`
/// @summary Create a one-use invitation to a hosted MCP chair
/// @description The authenticated room host reserves a waiting casual chair
/// and starts one bounded worker. Optional JSON `forward_reports: true`
/// permits that chair to file a report through the Gateway.
/// @security bearer
/// @path-param id: String "The game UUID"
/// @path-param seat: usize "The opponent chair, counted from 0"
/// @insert `SessionRefusals`
/// @return 201: `$Invitation` "The invitation for this seat"
/// @return 404: `$ErrorBody` "Hosted MCP is disabled or the chair was not found"
/// @return 409: `$ErrorBody` "The chair is occupied or its game has started"
/// @return 429: `$ErrorBody` "The worker or chair reservation budget is exhausted"
pub(crate) async fn provision(
    State(state): State<Shared>,
    Path((game, seat)): Path<(String, usize)>,
    request: Request,
) -> Result<(StatusCode, Json<Invitation>), Refusal> {
    let hosted = state.hosted_mcp.clone().ok_or_else(disabled)?;
    if !hosted.addressed(&request) {
        return Err(err(
            StatusCode::FORBIDDEN,
            "the request must use the configured Gateway origin",
        ));
    }
    let (parts, body) = request.into_parts();
    if parts.headers.get_all(header::AUTHORIZATION).iter().count() != 1
        || crate::bearer_token(&parts.headers).is_none()
    {
        return Err(err(StatusCode::UNAUTHORIZED, "a host session is required"));
    }
    let body = tokio::time::timeout(BODY_DEADLINE, to_bytes(body, MAX_BOOT_REQUEST))
        .await
        .map_err(|_| {
            err(
                StatusCode::REQUEST_TIMEOUT,
                "the reservation body timed out",
            )
        })?
        .map_err(|_| {
            err(
                StatusCode::PAYLOAD_TOO_LARGE,
                "the reservation body is too large",
            )
        })?;
    let setup: Setup = serde_json::from_slice(if body.is_empty() { b"{}" } else { &body })
        .map_err(|_| err(StatusCode::BAD_REQUEST, "the reservation body is invalid"))?;
    let (permit, grant) = {
        // As for the desktop reservation, the host's session stays under
        // Central's request barrier while the Gateway assigns the chair.
        let _guard = account_barrier(&state).await?;
        let reservation = chair::McpReservation::authorize(&state, &parts.headers).await?;
        let permit = hosted.capacity.clone().try_acquire_owned().map_err(|_| {
            err(
                StatusCode::TOO_MANY_REQUESTS,
                "hosted MCP worker capacity is full",
            )
        })?;
        (permit, reservation.assign(&state, game, seat)?.grant)
    };
    let (send, receive) = oneshot::channel();
    tokio::spawn(async move {
        let launched = hosted
            .launch(state, grant, setup.forward_reports, permit)
            .await;
        let _ = send.send(launched);
    });
    let launched = receive.await.map_err(|_| launch_failed())??;
    Ok((StatusCode::CREATED, Json(launched.into_invitation())))
}

/// @route DELETE /lobby/games/{id}/chairs/{seat}/mcp/hosted
/// @scope public
/// @operation-id `revoke_hosted_mcp_chair`
/// @summary Withdraw a hosted MCP chair and its invitation
/// @security bearer
/// @path-param id: String "The game UUID"
/// @path-param seat: usize "The opponent chair, counted from 0"
/// @insert `SessionRefusals`
/// @return 202: "The seat grant was withdrawn and its worker was asked to stop"
/// @return 404: `$ErrorBody` "No managed worker for this chair"
pub(crate) async fn revoke(
    State(state): State<Shared>,
    Path((game, seat)): Path<(String, usize)>,
    request: Request,
) -> Result<StatusCode, Refusal> {
    let hosted = state.hosted_mcp.as_ref().ok_or_else(disabled)?;
    if !hosted.addressed(&request) {
        return Err(err(
            StatusCode::FORBIDDEN,
            "the request must use the configured Gateway origin",
        ));
    }
    let _guard = account_barrier(&state).await?;
    let owner = crate::authed_session(&state, request.headers()).await?;
    let lobby = state.lobby.lock();
    if owner.guest
        || !lobby
            .games
            .get(&game)
            .is_some_and(|table| table.hosted_by(&owner.account_id))
    {
        return Err(err(
            StatusCode::FORBIDDEN,
            "only the room's current host can withdraw its worker",
        ));
    }
    let mut workers = hosted.workers.lock();
    let allocation = workers
        .iter()
        .find_map(|(id, lease)| (lease.game == game && lease.seat == seat).then_some(*id))
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no hosted MCP worker for this chair"))?;
    if let Some(lease) = workers.remove(&allocation) {
        lease.revoke();
    }
    Ok(StatusCode::ACCEPTED)
}

impl Hosted {
    async fn launch(
        self: Arc<Self>,
        state: Shared,
        grant: crate::routes::SeatGrant,
        forward_reports: bool,
        permit: tokio::sync::OwnedSemaphorePermit,
    ) -> Result<Launched, Refusal> {
        let token = Zeroizing::new(grant.seat_token);
        let enrollment = auth::new_token();
        let enrollment_digest = auth::token_hash(&enrollment);
        let until = Instant::now() + WORKER_LIFETIME;
        let bootstrap = worker::Bootstrap {
            upstream: format!("http://{}", self.upstream),
            bind: "127.0.0.1:0",
            game_id: &grant.game_id,
            seat: grant.seat,
            chair_token: &token,
            enrollment_sha256: &enrollment_digest,
            expires_unix: auth::now_secs().saturating_add(WORKER_LIFETIME.as_secs()),
            forward_reports,
        };
        let Ok(Ok(started)) =
            tokio::time::timeout(START_DEADLINE, worker::start(&self.executable, bootstrap)).await
        else {
            release(state, grant.game_id, &token).await;
            return Err(launch_failed());
        };
        let allocation = Uuid::now_v7();
        let lease = Arc::new(proxy::Lease::new(
            grant.game_id.clone(),
            grant.seat,
            started.port,
            BearerDigest::from_secret(&enrollment),
            until,
        ));
        self.workers.lock().insert(allocation, lease.clone());
        tokio::spawn({
            let hosted = self.clone();
            let lease = lease.clone();
            async move {
                let exited = started.wait(&lease).await;
                lease.revoke();
                hosted.workers.lock().remove(&allocation);
                if !exited {
                    release(state, grant.game_id, &token).await;
                }
                drop(permit);
            }
        });
        let path = format!("/mcp/seat/{allocation}");
        Ok(Launched {
            lease,
            invitation: Some(Invitation {
                mcp_url: self.public_path(&path),
                enrollment_url: self.public_path(&format!("{path}/enroll")),
                enrollment_token: enrollment,
                enroll_within_secs: 120,
            }),
        })
    }
}

async fn release(state: Shared, game: String, token: &str) {
    let mut headers = HeaderMap::new();
    if let Ok(mut bearer) = HeaderValue::from_str(&format!("Bearer {token}")) {
        bearer.set_sensitive(true);
        headers.insert(header::AUTHORIZATION, bearer);
        let _ = chair::leave(State(state), headers, Path(game)).await;
    }
}

fn disabled() -> Refusal {
    err(StatusCode::NOT_FOUND, "hosted MCP is disabled")
}

fn launch_failed() -> Refusal {
    err(
        StatusCode::SERVICE_UNAVAILABLE,
        "the hosted MCP worker could not start",
    )
}

/// @route POST /mcp/seat/{allocation}/enroll
/// @scope public
/// @operation-id `enroll_hosted_mcp_seat`
/// @summary Trade a one-use invitation for an assigned seat bearer
/// @path-param allocation: String "The allocation from the host's invitation"
/// @return 200: "An expiring seat bearer"
/// @return 401: "Missing, invalid or spent enrollment credential"
pub(crate) async fn enroll(
    State(state): State<Shared>,
    Path(allocation): Path<Uuid>,
    request: Request,
) -> Response {
    forward(state, allocation, request, proxy::Route::Enroll).await
}

/// @route POST /mcp/seat/{allocation}
/// @scope public
/// @operation-id `hosted_mcp_seat_tools`
/// @summary Discover and call an assigned seat's MCP tools
/// @path-param allocation: String "The allocation from the host's invitation"
/// @return 200: "An MCP JSON-RPC response for this seat"
/// @return 401: "Missing, invalid or expired seat bearer"
pub(crate) async fn tools(
    State(state): State<Shared>,
    Path(allocation): Path<Uuid>,
    request: Request,
) -> Response {
    forward(state, allocation, request, proxy::Route::Tools).await
}

async fn forward(
    state: Shared,
    allocation: Uuid,
    request: Request,
    route: proxy::Route,
) -> Response {
    let Some(hosted) = &state.hosted_mcp else {
        return disabled().into_response();
    };
    if !hosted.addressed(&request) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let lease = hosted.workers.lock().get(&allocation).cloned();
    let Some(lease) = lease else {
        return proxy::unauthorized();
    };
    lease
        .forward(&hosted.client, &hosted.requests, request, route)
        .await
}
