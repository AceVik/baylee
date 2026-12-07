//! Credential and size fences at the Gateway edge. Only known workers are dialed.
use super::{BODY_DEADLINE, ENROLLMENT_WINDOW};
use axum::{
    body::{Body, Bytes, to_bytes},
    extract::Request,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse as _, Response},
};
use baylee_mcp::http::BearerDigest;
use http_body_util::{BodyExt as _, Full, Limited};
use hyper_util::{
    client::legacy::{Client as HyperClient, connect::HttpConnector},
    rt::{TokioExecutor, TokioTimer},
};
use serde::Deserialize;
use std::{
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{
    sync::{Semaphore, watch},
    time::Instant,
};

const MAX_REQUEST: usize = 64 * 1024;
const MAX_REPLY: usize = 4 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(40);
const CLIENT_HEADERS: &[&str] = &[
    "authorization",
    "accept",
    "content-type",
    "mcp-protocol-version",
    "mcp-method",
    "mcp-name",
];
const WORKER_HEADERS: &[&str] = &["content-type", "retry-after", "www-authenticate"];

#[cfg(test)]
mod tests;

pub(super) type Client = HyperClient<HttpConnector, Full<Bytes>>;

pub(super) fn client() -> Client {
    let mut connector = HttpConnector::new();
    connector.set_connect_timeout(Some(Duration::from_secs(1)));
    HyperClient::builder(TokioExecutor::new())
        .pool_timer(TokioTimer::new())
        .pool_idle_timeout(Duration::from_secs(15))
        .pool_max_idle_per_host(1)
        .build(connector)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Route {
    Enroll,
    Tools,
}

impl Route {
    const fn path(self) -> &'static str {
        match self {
            Self::Enroll => "/mcp/seat/enroll",
            Self::Tools => "/mcp/seat",
        }
    }
}

pub(super) struct Lease {
    pub(super) game: String,
    pub(super) seat: usize,
    port: u16,
    enrollment: BearerDigest,
    active: OnceLock<BearerDigest>,
    confirmed: AtomicBool,
    first_call_until: Instant,
    until: Instant,
    enrollments: Semaphore,
    calls: Semaphore,
    revoked: watch::Sender<bool>,
}

#[derive(Deserialize)]
struct Issued {
    access_token: String,
}

/// A lost worker reply can leave an issued credential that never reaches
/// its client. Retire the worker unless the response settles the attempt.
struct EnrollmentAttempt<'a> {
    lease: &'a Lease,
    settled: bool,
}

impl Drop for EnrollmentAttempt<'_> {
    fn drop(&mut self) {
        if !self.settled {
            self.lease.revoke();
        }
    }
}

impl Lease {
    pub(super) fn new(
        game: String,
        seat: usize,
        port: u16,
        enrollment: BearerDigest,
        until: Instant,
    ) -> Self {
        Self {
            game,
            seat,
            port,
            enrollment,
            until,
            active: OnceLock::new(),
            confirmed: AtomicBool::new(false),
            first_call_until: until.min(Instant::now() + ENROLLMENT_WINDOW),
            enrollments: Semaphore::new(1),
            calls: Semaphore::new(8),
            revoked: watch::channel(false).0,
        }
    }

    pub(super) fn revoke(&self) {
        self.revoked.send_replace(true);
    }

    pub(super) async fn revoked(&self) {
        let _ = self.revoked.subscribe().wait_for(|revoked| *revoked).await;
    }

    pub(super) async fn retired(&self) {
        if !self.confirmed.load(Ordering::Relaxed) {
            if tokio::time::timeout_at(self.first_call_until, self.revoked())
                .await
                .is_ok()
            {
                return;
            }
            if !self.confirmed.load(Ordering::Relaxed) {
                self.revoke();
                return;
            }
        }
        if tokio::time::timeout_at(self.until, self.revoked())
            .await
            .is_err()
        {
            self.revoke();
        }
    }

    fn accepts(&self, route: Route, token: &str) -> bool {
        match route {
            Route::Enroll => self.active.get().is_none() && self.enrollment.accepts(token),
            Route::Tools => self
                .active
                .get()
                .is_some_and(|digest| digest.accepts(token)),
        }
    }

    pub(super) async fn forward(
        &self,
        client: &Client,
        global_requests: &Semaphore,
        request: Request,
        route: Route,
    ) -> Response {
        let permit_pool = if route == Route::Enroll {
            &self.enrollments
        } else {
            &self.calls
        };
        let now = Instant::now();
        if self.until <= now
            || (self.first_call_until <= now && !self.confirmed.load(Ordering::Relaxed))
            || *self.revoked.borrow()
            || request
                .headers()
                .get_all(header::AUTHORIZATION)
                .iter()
                .count()
                != 1
        {
            return unauthorized();
        }
        if !crate::bearer_token(request.headers()).is_some_and(|token| self.accepts(route, token)) {
            return unauthorized();
        }
        if route == Route::Tools {
            self.confirmed.store(true, Ordering::Relaxed);
        }
        let Ok(_permit) = permit_pool.try_acquire() else {
            return StatusCode::TOO_MANY_REQUESTS.into_response();
        };
        // The enrollment permit serializes writes to the seat digest.
        if route == Route::Enroll && self.active.get().is_some() {
            return unauthorized();
        }
        let Ok(_global_permit) = global_requests.try_acquire() else {
            return StatusCode::TOO_MANY_REQUESTS.into_response();
        };
        tokio::select! {
            biased;
            () = self.revoked() => unauthorized(),
            () = tokio::time::sleep_until(self.until) => unauthorized(),
            () = tokio::time::sleep(TIMEOUT) => {
                StatusCode::REQUEST_TIMEOUT.into_response()
            }
            response = self.exchange(client, request, route) => response,
        }
    }

    async fn exchange(&self, client: &Client, request: Request, route: Route) -> Response {
        let (parts, body) = request.into_parts();
        let request_limit = if route == Route::Enroll {
            0
        } else {
            MAX_REQUEST
        };
        let request = match tokio::time::timeout(BODY_DEADLINE, to_bytes(body, request_limit)).await
        {
            Ok(Ok(bytes)) => bytes,
            Ok(Err(_)) => return StatusCode::PAYLOAD_TOO_LARGE.into_response(),
            Err(_) => return StatusCode::REQUEST_TIMEOUT.into_response(),
        };
        let mut outbound =
            hyper::Request::post(format!("http://127.0.0.1:{}{}", self.port, route.path()));
        for &name in CLIENT_HEADERS {
            let mut values = parts.headers.get_all(name).iter();
            if let Some(value) = values.next() {
                if values.next().is_some() {
                    return StatusCode::BAD_REQUEST.into_response();
                }
                let mut value = value.clone();
                if name == "authorization" {
                    value.set_sensitive(true);
                }
                outbound = outbound.header(name, value);
            }
        }
        let Ok(outbound) = outbound.body(Full::new(request)) else {
            return StatusCode::BAD_REQUEST.into_response();
        };
        let mut enrollment = if route == Route::Enroll {
            Some(EnrollmentAttempt {
                lease: self,
                settled: false,
            })
        } else {
            None
        };
        let Ok(upstream) = client.request(outbound).await else {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        };
        let (parts, body) = upstream.into_parts();
        let Ok(body) = Limited::new(body, MAX_REPLY)
            .collect()
            .await
            .map(http_body_util::Collected::to_bytes)
        else {
            return StatusCode::BAD_GATEWAY.into_response();
        };
        if let Some(attempt) = &mut enrollment {
            if parts.status.is_success() {
                if !self.remember(&body) {
                    return StatusCode::BAD_GATEWAY.into_response();
                }
                attempt.settled = true;
            } else if parts.status == StatusCode::SERVICE_UNAVAILABLE {
                // The worker has no current authority or could not generate
                // a credential. It preserves the enrollment secret on 503.
                attempt.settled = true;
            }
        }
        let mut response = Response::new(Body::from(body));
        *response.status_mut() = parts.status;
        for &name in WORKER_HEADERS {
            if let Some(value) = parts.headers.get(name) {
                response.headers_mut().insert(name, value.clone());
            }
        }
        response
    }

    fn remember(&self, body: &[u8]) -> bool {
        let Ok(issued) = serde_json::from_slice::<Issued>(body) else {
            return false;
        };
        let issued = zeroize::Zeroizing::new(issued.access_token);
        if !BearerDigest::valid_token(&issued) || self.enrollment.matches(&issued) {
            return false;
        }
        self.active.set(BearerDigest::from_secret(&issued)).is_ok()
    }
}

pub(super) fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        [(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"))],
    )
        .into_response()
}
