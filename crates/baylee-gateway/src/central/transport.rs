//! The bridge's exchange with Central, on the runtime.
//!
//! The gateway's own business goes through here, its catch-up on revocations
//! above all, so an exchange holds a task and no thread:
//! `baylee_account::CentralHttp`, which a report's upload and the key fetch
//! still use, blocks a thread for as long as Central takes. The settings are
//! that transport's, and they are the point of it: TLS verified against the
//! `WebPKI` roots, no proxy, no redirect followed, `https` only on the live
//! endpoint, and every wait bounded.
//!
//! **One thing is deliberately stricter.** `401` is Central refusing this
//! gateway's credential. So nothing else may read as `Rejected` here: a status
//! Central does not send, the wrong content type and a body that does not
//! decode are what something in the way sends, and read as `Unavailable`.

use baylee_account::{Endpoint, Error, Token, wire};
use bytes::Bytes;
use http_body_util::{BodyExt as _, Full, Limited};
use hyper::body::Incoming;
use hyper::header::{AUTHORIZATION, CONTENT_TYPE, HeaderValue};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::{TokioExecutor, TokioTimer};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// How long one attempt may take, as `CentralHttp`'s.
const ONE_ATTEMPT: Duration = Duration::from_secs(10);

/// How long a connection may take to open, as `CentralHttp`'s.
const CONNECTING: Duration = Duration::from_secs(3);

/// How long a connection stays open unused.
const IDLE: Duration = Duration::from_secs(60);

/// The waits before asking again after Central said it was busy before it
/// started, as `CentralHttp`'s.
const BUSY_WAITS: [Duration; 3] = [
    Duration::from_millis(100),
    Duration::from_millis(250),
    Duration::from_millis(700),
];

/// Why a direct JSON route was not answered as asked, for the gateway's log
/// (`post_json`). It carries no body, header or credential, so it may be
/// logged whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    /// Central answered with this status (after the busy retries, for `429`).
    Status(u16),
    /// No answer within [`ONE_ATTEMPT`].
    TimedOut,
    /// The connection could not be made, or it broke before the answer.
    Unreachable,
    /// A `200` that was not the JSON it should be.
    Malformed,
}

impl Failure {
    /// What [`Transport::exchange`] says for the same answer.
    pub(crate) const fn error(self) -> Error {
        match self {
            Self::Status(401) => Error::Rejected,
            Self::Status(403) => Error::TermsRequired,
            Self::Status(409) => Error::Conflict,
            Self::Status(429) => Error::Busy,
            Self::Status(central_api::UPDATE_REQUIRED_STATUS) => Error::UpdateRequired,
            Self::Status(_) | Self::TimedOut | Self::Unreachable | Self::Malformed => {
                Error::Unavailable
            }
        }
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Status(status) => write!(f, "Central answered {status}"),
            Self::TimedOut => write!(
                f,
                "no answer from Central within {}s",
                ONE_ATTEMPT.as_secs()
            ),
            Self::Unreachable => f.write_str("Central could not be reached"),
            Self::Malformed => f.write_str("Central's answer was not the expected JSON"),
        }
    }
}

/// One trusted Central endpoint, and the connections kept open to it.
pub(super) struct Transport {
    client: Client<HttpsConnector<HttpConnector>, Full<Bytes>>,
    origin: String,
    url: String,
    /// When Central last could not be reached; `None` once it is again.
    unreached: parking_lot::Mutex<Option<Instant>>,
}

impl Transport {
    /// Opens nothing yet.
    pub(super) fn new(endpoint: &Endpoint) -> Self {
        let mut http = HttpConnector::new();
        http.enforce_http(false);
        http.set_connect_timeout(Some(CONNECTING));
        http.set_nodelay(true);
        #[expect(
            deprecated,
            reason = "hyper-rustls 0.27.11 deprecates the process-default provider, which with only rustls's ring feature is ring; it stays until the owner decides on aws-lc-rs"
        )]
        let tls = HttpsConnectorBuilder::new().with_webpki_roots();
        let connector = if endpoint.legacy_origin().is_some() {
            tls.https_only().enable_http1().wrap_connector(http)
        } else {
            tls.https_or_http().enable_http1().wrap_connector(http)
        };
        Self {
            client: Client::builder(TokioExecutor::new())
                .pool_timer(TokioTimer::new())
                .pool_idle_timeout(IDLE)
                .build(connector),
            origin: endpoint.origin().to_owned(),
            url: endpoint.native_url(),
            unreached: parking_lot::Mutex::default(),
        }
    }

    /// Whether the last request sent, whoever's it was, did not reach Central
    /// and that is less than `lately` ago. An answer that refuses is one.
    pub(super) fn unreached(&self, lately: Duration) -> bool {
        self.unreached
            .lock()
            .is_some_and(|since| since.elapsed() < lately)
    }

    /// Sends `request`; `None` when no answer to it began.
    async fn reach(
        &self,
        request: hyper::Request<Full<Bytes>>,
    ) -> Option<hyper::Response<Incoming>> {
        let response = self.client.request(request).await.ok();
        *self.unreached.lock() = response.is_none().then(Instant::now);
        response
    }

    /// One request under `bearer`, asked again while Central is busy.
    ///
    /// # Errors
    /// `Rejected` only for Central's own `401` (the module says why), `Busy`,
    /// `Conflict` and `TermsRequired` as it says them, `Unavailable` otherwise.
    pub(super) async fn exchange(
        &self,
        request: &wire::Request,
        bearer: Option<&Token>,
    ) -> Result<wire::Response, Error> {
        let (body, bearer) = sealed(request, bearer)?;
        for wait in BUSY_WAITS {
            match self.attempt(body.clone(), bearer.as_ref()).await {
                Err(Error::Busy) => tokio::time::sleep(wait).await,
                answer => return answer,
            }
        }
        self.attempt(body, bearer.as_ref()).await
    }

    /// As [`Self::exchange`], asked one single time: whoever asks again does so
    /// without keeping anyone else waiting meanwhile.
    ///
    /// # Errors
    /// As [`Self::exchange`].
    pub(super) async fn once(
        &self,
        request: &wire::Request,
        bearer: &Token,
    ) -> Result<wire::Response, Error> {
        let (body, bearer) = sealed(request, Some(bearer))?;
        self.attempt(body, bearer.as_ref()).await
    }

    async fn attempt(
        &self,
        body: Bytes,
        bearer: Option<&HeaderValue>,
    ) -> Result<wire::Response, Error> {
        tokio::time::timeout(ONE_ATTEMPT, self.send(body, bearer))
            .await
            .unwrap_or(Err(Error::Unavailable))
    }

    async fn send(
        &self,
        body: Bytes,
        bearer: Option<&HeaderValue>,
    ) -> Result<wire::Response, Error> {
        let mut request = hyper::Request::post(self.url.as_str())
            .header(CONTENT_TYPE, "application/json")
            .header(central_api::advent::framing::CAPABILITY_HEADER, "1")
            .header(central_api::PROTOCOL_HEADER, central_api::PROTOCOL_VERSION)
            .body(Full::new(body))
            .map_err(|_| Error::Unavailable)?;
        if let Some(bearer) = bearer {
            request.headers_mut().insert(AUTHORIZATION, bearer.clone());
        }
        let response = self.reach(request).await.ok_or(Error::Unavailable)?;
        let (parts, body) = response.into_parts();
        match parts.status.as_u16() {
            200 => {}
            401 => return Err(Error::Rejected),
            403 => return Err(Error::TermsRequired),
            409 => return Err(Error::Conflict),
            429 => return Err(Error::Busy),
            central_api::UPDATE_REQUIRED_STATUS => return Err(Error::UpdateRequired),
            _ => return Err(Error::Unavailable),
        }
        if parts.headers.get(CONTENT_TYPE).map(HeaderValue::as_bytes) != Some(b"application/json") {
            return Err(Error::Unavailable);
        }
        let bytes = Limited::new(body, central_api::MAX_WIRE_BYTES)
            .collect()
            .await
            .map_err(|_| Error::Unavailable)?
            .to_bytes();
        central_api::decode(&Zeroizing::new(bytes.to_vec())).map_err(|_| Error::Unavailable)
    }

    /// Sends one authenticated JSON POST to a direct Central route under `path`
    /// (e.g. `/v1/advent/complete`), retrying `429 Busy` like [`Self::exchange`].
    ///
    /// # Errors
    /// What went wrong, as [`Failure`]; [`Failure::error`] is the same
    /// reading as [`Self::exchange`]'s.
    pub(super) async fn post_json<Req, Resp>(
        &self,
        path: &str,
        request: &Req,
        bearer: &Token,
        accept_framing: bool,
    ) -> Result<Resp, Failure>
    where
        Req: serde::Serialize,
        Resp: serde::de::DeserializeOwned,
    {
        let encoded = serde_json::to_vec(request).map_err(|_| Failure::Malformed)?;
        let body = Bytes::from_owner(Zeroizing::new(encoded));
        let bearer = json_bearer(bearer)?;
        let url = format!("{}{}", self.origin, path);
        for wait in BUSY_WAITS {
            match self
                .attempt_json(&url, body.clone(), &bearer, accept_framing)
                .await
            {
                Err(Failure::Status(429)) => tokio::time::sleep(wait).await,
                answer => return answer,
            }
        }
        self.attempt_json(&url, body, &bearer, accept_framing).await
    }

    /// One authenticated JSON POST that Central may take `patience` over, for
    /// an answer of at most `most` bytes. Not asked again: whoever waits this
    /// long has set work going.
    ///
    /// # Errors
    /// What went wrong, as [`Failure`].
    pub(super) async fn post_json_once<Req: serde::Serialize, Resp: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        request: &Req,
        bearer: &Token,
        patience: Duration,
        most: usize,
    ) -> Result<Resp, Failure> {
        let body = serde_json::to_vec(request).map_err(|_| Failure::Malformed)?;
        let bearer = json_bearer(bearer)?;
        let url = format!("{}{}", self.origin, path);
        let sent = self.send_json(&url, Bytes::from(body), &bearer, false, most);
        tokio::time::timeout(patience, sent)
            .await
            .unwrap_or(Err(Failure::TimedOut))
    }

    async fn attempt_json<Resp: serde::de::DeserializeOwned>(
        &self,
        url: &str,
        body: Bytes,
        bearer: &HeaderValue,
        accept_framing: bool,
    ) -> Result<Resp, Failure> {
        tokio::time::timeout(
            ONE_ATTEMPT,
            self.send_json(
                url,
                body,
                bearer,
                accept_framing,
                central_api::MAX_WIRE_BYTES,
            ),
        )
        .await
        .unwrap_or(Err(Failure::TimedOut))
    }

    async fn send_json<Resp: serde::de::DeserializeOwned>(
        &self,
        url: &str,
        body: Bytes,
        bearer: &HeaderValue,
        accept_framing: bool,
        most: usize,
    ) -> Result<Resp, Failure> {
        let mut builder = hyper::Request::post(url)
            .header(CONTENT_TYPE, "application/json")
            .header(central_api::PROTOCOL_HEADER, central_api::PROTOCOL_VERSION)
            .header(AUTHORIZATION, bearer.clone());
        if accept_framing {
            builder = builder.header(central_api::advent::framing::CAPABILITY_HEADER, "1");
        }
        let request = builder
            .body(Full::new(body))
            .map_err(|_| Failure::Malformed)?;
        let response = self.reach(request).await.ok_or(Failure::Unreachable)?;
        let (parts, body) = response.into_parts();
        if parts.status.as_u16() != 200 {
            return Err(Failure::Status(parts.status.as_u16()));
        }
        if parts.headers.get(CONTENT_TYPE).map(HeaderValue::as_bytes) != Some(b"application/json") {
            return Err(Failure::Malformed);
        }
        let bytes = Limited::new(body, most)
            .collect()
            .await
            .map_err(|_| Failure::Unreachable)?
            .to_bytes();
        serde_json::from_slice(&bytes).map_err(|_| Failure::Malformed)
    }
}

/// The `Authorization` of a direct JSON route.
fn json_bearer(bearer: &Token) -> Result<HeaderValue, Failure> {
    let mut value =
        HeaderValue::from_str(bearer.bearer().as_str()).map_err(|_| Failure::Malformed)?;
    value.set_sensitive(true);
    Ok(value)
}

/// A request's body and its `Authorization`.
fn sealed(
    request: &wire::Request,
    bearer: Option<&Token>,
) -> Result<(Bytes, Option<HeaderValue>), Error> {
    // Wiped when the last attempt lets go of it: a request can carry a lease.
    let body = Bytes::from_owner(Zeroizing::new(central_api::encode(request)?));
    let bearer = bearer
        .map(|token| {
            HeaderValue::from_str(token.bearer().as_str()).map(|mut value| {
                value.set_sensitive(true);
                value
            })
        })
        .transpose()
        .map_err(|_| Error::Unavailable)?;
    Ok((body, bearer))
}
