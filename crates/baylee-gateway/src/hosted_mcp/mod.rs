//! Public access to one Gateway-managed, privately listening seat worker.
mod http;
mod proxy;
mod worker;

#[cfg(test)]
mod tests;

pub(crate) use http::routes;

use crate::{Shared, auth, chair};
use axum::{
    extract::{ConnectInfo, Path, Request, State},
    http::{HeaderMap, HeaderValue, header},
};
use baylee_mcp::http::BearerDigest;
use parking_lot::Mutex;
use serde::Serialize;
use std::{
    collections::BTreeMap,
    ffi::OsString,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    path::PathBuf,
    sync::Arc,
    time::Duration,
};
use tokio::{sync::Semaphore, time::Instant};
use url::{Position, Url};
use uuid::Uuid;
use zeroize::Zeroizing;

const MAX_WORKERS: usize = 16;
const MAX_ACTIVE_REQUESTS: usize = 32;
const WORKER_LIFETIME: Duration = Duration::from_hours(4);
const START_DEADLINE: Duration = Duration::from_secs(8);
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

impl Hosted {
    async fn launch(
        self: Arc<Self>,
        state: Shared,
        grant: crate::routes::SeatGrant,
        forward_reports: bool,
        permit: tokio::sync::OwnedSemaphorePermit,
    ) -> Result<Launched, ()> {
        let token = Zeroizing::new(grant.seat_token);
        let enrollment = auth::new_token();
        let enrollment_digest = auth::token_hash(&enrollment);
        let start = Instant::now();
        let until = start + WORKER_LIFETIME;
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
            return Err(());
        };
        let allocation = Uuid::now_v7();
        let lease = Arc::new(proxy::Lease::new(
            grant.game_id.clone(),
            grant.seat,
            started.port,
            BearerDigest::from_secret(&enrollment),
            start,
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
        let enroll_within_secs = lease.first_use.remaining(Instant::now()).as_secs();
        Ok(Launched {
            lease,
            invitation: Some(Invitation {
                mcp_url: self.public_path(&path),
                enrollment_url: self.public_path(&format!("{path}/enroll")),
                enrollment_token: enrollment,
                enroll_within_secs,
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
