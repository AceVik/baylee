//! Admission, one-time enrollment, and bounded request lifetimes.
use super::super::ipc;
use axum::{
    Json,
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::{IntoResponse as _, Response},
};
use baylee_mcp::http::{BearerDigest, EnrollmentWindow, bearer, loopback_request};
use serde::Serialize;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::{Semaphore, watch};
use tokio::time::Instant;

const HTTP_DEADLINE: Duration = Duration::from_secs(35);

pub(super) struct Access {
    enrollment: BearerDigest,
    enrollment_window: EnrollmentWindow,
    credential: OnceLock<BearerDigest>,
    until: Instant,
    requests: Semaphore,
    authorized: watch::Receiver<bool>,
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        [(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"))],
    )
        .into_response()
}

#[derive(Serialize)]
struct SeatGrant<'a> {
    access_token: &'a str,
    token_type: &'static str,
    expires_in: u64,
}

pub(super) async fn enroll(State(access): State<Arc<Access>>, request: Request) -> Response {
    let headers = request.headers();
    if !loopback_request(request.uri(), headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    if access.enrollment_window.remaining(Instant::now()).is_zero()
        || access.credential.get().is_some()
        || !bearer(headers).is_some_and(|token| access.enrollment.accepts(token))
    {
        return unauthorized();
    }
    if !*access.authorized.borrow() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    if headers.contains_key(header::TRANSFER_ENCODING)
        || headers
            .get(header::CONTENT_LENGTH)
            .is_some_and(|value| value != "0")
    {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let Ok(token) = ipc::secret() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    if access
        .credential
        .set(BearerDigest::from_secret(&token))
        .is_err()
    {
        return unauthorized();
    }
    Json(SeatGrant {
        access_token: &token,
        token_type: "Bearer",
        expires_in: access
            .until
            .saturating_duration_since(Instant::now())
            .as_secs(),
    })
    .into_response()
}

pub(super) async fn admit(
    State(access): State<Arc<Access>>,
    request: Request,
    next: Next,
) -> Response {
    if !loopback_request(request.uri(), request.headers()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    if !access.admits_tool(bearer(request.headers()), Instant::now()) {
        return unauthorized();
    }
    let mut authorized = access.authorized.clone();
    if !*authorized.borrow() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    let Ok(_permit) = access.requests.try_acquire() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    let deadline = access.until.min(Instant::now() + HTTP_DEADLINE);
    tokio::select! {
        biased;
        _ = authorized.wait_for(|confirmed| !confirmed) => {
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
        () = tokio::time::sleep_until(deadline) => StatusCode::REQUEST_TIMEOUT.into_response(),
        response = next.run(request) => response,
    }
}

pub(super) async fn no_cache(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

impl Access {
    pub(super) fn new(
        enrollment: BearerDigest,
        since: Instant,
        until: Instant,
        authorized: watch::Receiver<bool>,
    ) -> Self {
        Self {
            enrollment,
            enrollment_window: EnrollmentWindow::new(since, until),
            credential: OnceLock::new(),
            until,
            requests: Semaphore::new(8),
            authorized,
        }
    }

    fn admits_tool(&self, bearer: Option<&str>, now: Instant) -> bool {
        now < self.until
            && self
                .credential
                .get()
                .is_some_and(|digest| bearer.is_some_and(|token| digest.accepts(token)))
            && self.enrollment_window.confirm(now)
    }

    /// Whether an MCP client has enrolled.
    pub(super) fn enrolled(&self) -> bool {
        self.credential.get().is_some()
    }

    pub(super) async fn enrollment_lapsed(&self) {
        self.enrollment_window.unused().await;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use baylee_mcp::http::ENROLLMENT_WINDOW;

    #[tokio::test]
    async fn only_presenting_the_issued_bearer_keeps_the_worker_alive() {
        let start = Instant::now() - ENROLLMENT_WINDOW;
        let first_deadline = start + ENROLLMENT_WINDOW;
        let expiry = first_deadline + Duration::from_secs(60);
        let token = "b".repeat(64);
        let issued = || {
            let access = Access::new(
                BearerDigest::from_secret(&"a".repeat(64)),
                start,
                expiry,
                watch::channel(true).1,
            );
            assert!(
                access
                    .credential
                    .set(BearerDigest::from_secret(&token))
                    .is_ok()
            );
            access
        };
        let lost = issued();
        assert!(!lost.admits_tool(None, start));
        assert!(!lost.admits_tool(Some(&"c".repeat(64)), start));
        assert!(!lost.admits_tool(Some(&token), first_deadline));
        tokio::time::timeout(Duration::from_secs(1), lost.enrollment_lapsed())
            .await
            .unwrap();

        let active = issued();
        assert!(active.admits_tool(Some(&token), start));
        assert!(active.admits_tool(Some(&token), first_deadline));
        assert!(!active.admits_tool(Some(&token), expiry));
        assert!(
            tokio::time::timeout(Duration::from_millis(10), active.enrollment_lapsed())
                .await
                .is_err()
        );
    }
}
