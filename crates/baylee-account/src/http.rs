use crate::{
    Bearer, Endpoint, Error, Token,
    reports::{self, Part, ReportIntake},
    wire::{Request, Response},
};
use std::{
    io::Read,
    sync::{Mutex, PoisonError},
    time::{Duration, SystemTime},
};
use zeroize::Zeroizing;

/// Strict native credential transport, bound to one trusted Central endpoint.
pub struct CentralHttp {
    endpoint: Endpoint,
    agent: ureq::Agent,
    last_bearer: Mutex<Option<Zeroizing<String>>>,
    clock_offset: Mutex<Option<i64>>,
}

impl CentralHttp {
    /// Construct without network activity. TLS verification is always enabled.
    #[must_use]
    pub fn new(endpoint: Endpoint) -> Self {
        let agent = agent(endpoint.legacy_origin().is_some());
        Self {
            endpoint,
            agent,
            last_bearer: Mutex::new(None),
            clock_offset: Mutex::new(None),
        }
    }

    /// Trusted endpoint selected locally, never from a gateway response.
    #[must_use]
    pub const fn endpoint(&self) -> &Endpoint {
        &self.endpoint
    }

    /// Returns a zeroizing copy of the active bearer header, if authenticated.
    #[must_use]
    pub fn last_bearer(&self) -> Option<Zeroizing<String>> {
        self.last_bearer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// How far Central's clock is ahead of this computer's, in milliseconds,
    /// by its last answer; `None` before one. Good to a second and the time
    /// the answer took.
    #[must_use]
    pub fn clock_offset(&self) -> Option<i64> {
        *self
            .clock_offset
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn hear_clock(&self, response: &ureq::http::Response<ureq::Body>) {
        let date = response.headers().get("Date").and_then(|v| v.to_str().ok());
        if let Some(offset) = date.and_then(|date| offset_of(date, now())) {
            *self
                .clock_offset
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(offset);
        }
    }

    /// Central's published signing keys, as the JWKS document it serves: only
    /// from the endpoint this transport was built with, never from anything a
    /// token says, and bounded before it is read. The caller parses it.
    ///
    /// # Errors
    /// Reports transport failure, any answer but a key set, and one too long.
    pub fn jwks(&self) -> Result<Vec<u8>, Error> {
        /// Central's limit on the document (`central_crypto::jwt::MAX_JWKS_BYTES`).
        const MAX_JWKS_BYTES: u64 = 16 * 1024;
        let url = format!("{}/.well-known/jwks.json", self.endpoint.origin());
        let mut response = self.agent.get(url).call().map_err(|_| Error::Unavailable)?;
        match response.status().as_u16() {
            200 => {}
            429 => return Err(Error::Busy),
            500..=599 => return Err(Error::Unavailable),
            _ => return Err(Error::Rejected),
        }
        let kind = response
            .headers()
            .get("Content-Type")
            .and_then(|value| value.to_str().ok());
        if kind != Some("application/jwk-set+json") {
            return Err(Error::Rejected);
        }
        let mut bytes = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take(MAX_JWKS_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Unavailable)?;
        if u64::try_from(bytes.len()).map_or(true, |read| read > MAX_JWKS_BYTES) {
            return Err(Error::Rejected);
        }
        Ok(bytes)
    }

    /// Exchange a bounded native request. Remote errors are deliberately discarded.
    ///
    /// # Errors
    /// Reports generic auth/transport/conflict/capacity failures; never follows a redirect.
    pub fn exchange(
        &self,
        request: &Request,
        bearer: Option<Bearer<'_>>,
    ) -> Result<Response, Error> {
        let bytes = Zeroizing::new(central_api::encode(request)?);
        // A legacy password crosses once (`docs/central-login.md` §"Legacy
        // migration"): a refusal before execution is answered, not retried.
        let attempts = if matches!(request, Request::LegacyLogin { .. }) {
            &[][..]
        } else {
            &[100, 250, 700][..]
        };
        if let Some(token) = bearer {
            *self
                .last_bearer
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(token.header());
        }
        if matches!(request, Request::Logout) {
            *self
                .last_bearer
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = None;
        }
        retry_busy(
            attempts,
            || {
                let mut asked = self
                    .agent
                    .post(self.endpoint.native_url())
                    .header("Content-Type", "application/json")
                    .header(central_api::advent::framing::CAPABILITY_HEADER, "1")
                    .header(central_api::PROTOCOL_HEADER, central_api::PROTOCOL_VERSION);
                if let Some(token) = bearer {
                    asked = asked.header("Authorization", token.header().as_str());
                }
                let response = asked
                    .send(bytes.as_slice())
                    .map_err(|_| Error::Unavailable)?;
                self.hear_clock(&response);
                decode_response(response)
            },
            pause,
        )
    }

    /// File a report's metadata with Central (`POST /v1/reports`) under
    /// `bearer`, the gateway's own credential; Central's id for it. A
    /// refusal before execution (`429`) is asked again a little later.
    ///
    /// # Errors
    /// `Rejected` for a credential or a report Central refuses (it answers
    /// both `401`), `Busy` past its budgets, `Unavailable` without an answer.
    pub fn file_report(&self, intake: &ReportIntake, bearer: &Token) -> Result<[u8; 16], Error> {
        if intake.bughunter.is_some() && !intake.validate() {
            return Err(Error::Rejected);
        }
        let body = Zeroizing::new(serde_json::to_vec(intake).map_err(|_| Error::Rejected)?);
        if body.len() > reports::MAX_INTAKE_BYTES {
            return Err(Error::Rejected);
        }
        let url = format!("{}/v1/reports", self.endpoint.origin());
        retry_busy(
            &[250, 1_000],
            || {
                let response = self
                    .agent
                    .post(&url)
                    .header("Content-Type", "application/json")
                    .header("Authorization", bearer.bearer().as_str())
                    .header(central_api::PROTOCOL_HEADER, central_api::PROTOCOL_VERSION)
                    .send(body.as_slice())
                    .map_err(|_| Error::Unavailable)?;
                filed(response)
            },
            pause,
        )
    }

    /// Send a part `report` announced (`PUT /v1/reports/{id}/{part}`), the
    /// gzip as its raw body, within the hour after the report. Central
    /// takes two at a time from everyone; a part it had no slot for (`429`),
    /// or that got no answer, is sent again after [`PART_WAITS`]: at most
    /// five sends of up to [`UPLOAD_TIME`] each and 70 s of waiting.
    ///
    /// # Errors
    /// `Conflict` when Central already holds it (a retried upload that had
    /// landed), `Rejected` for one it does not expect or whose length or
    /// hash is not the announced one, `Busy`, `Unavailable`.
    pub fn put_report_part(
        &self,
        report: &[u8; 16],
        part: Part,
        gzip: &[u8],
        bearer: &Token,
    ) -> Result<(), Error> {
        let agent = agent_for(self.endpoint.legacy_origin().is_some(), UPLOAD_TIME);
        let url = format!(
            "{}/v1/reports/{}/{}",
            self.endpoint.origin(),
            reports::id_hex(report),
            part.as_str()
        );
        retry_on(
            &PART_WAITS,
            |why| matches!(why, Error::Busy | Error::Unavailable),
            || {
                let response = agent
                    .put(&url)
                    .header("Content-Type", "application/gzip")
                    .header("Authorization", bearer.bearer().as_str())
                    .header(central_api::PROTOCOL_HEADER, central_api::PROTOCOL_VERSION)
                    .send(gzip)
                    .map_err(|_| Error::Unavailable)?;
                match response.status().as_u16() {
                    204 => Ok(()),
                    status => Err(refusal(status)),
                }
            },
            pause,
        )
    }
}

/// How long a part's upload may take in all: Central's own bound on one.
const UPLOAD_TIME: Duration = Duration::from_secs(60);

/// The waits before a part is sent again: together longer than one upload
/// may hold a slot at Central ([`UPLOAD_TIME`]), so a part that found both
/// taken by other gateways' uploads still gets one.
const PART_WAITS: [u64; 4] = [2_000, 8_000, 20_000, 40_000];

/// The time of day; a page's from the browser, which `std` has no clock for.
fn now() -> SystemTime {
    #[cfg(target_arch = "wasm32")]
    return web_time::web::SystemTimeExt::to_std(web_time::SystemTime::now());
    #[cfg(not(target_arch = "wasm32"))]
    SystemTime::now()
}

/// Waits; `std` cannot in a page.
fn pause(time: Duration) {
    #[cfg(target_arch = "wasm32")]
    crate::page::sleep(time);
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::sleep(time);
}

/// What a status other than success says.
const fn refusal(status: u16) -> Error {
    match status {
        409 => Error::Conflict,
        central_api::UPDATE_REQUIRED_STATUS => Error::UpdateRequired,
        429 => Error::Busy,
        500..=599 => Error::Unavailable,
        _ => Error::Rejected,
    }
}

/// Central's answer to a filed report: `201 {"report_id": "<32 hex>"}`.
fn filed(mut response: ureq::http::Response<ureq::Body>) -> Result<[u8; 16], Error> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Filed {
        report_id: String,
    }
    match response.status().as_u16() {
        201 => {}
        status => return Err(refusal(status)),
    }
    let json = response
        .headers()
        .get("Content-Type")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("application/json"));
    if !json {
        return Err(Error::Rejected);
    }
    let mut bytes = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(256)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::Unavailable)?;
    let filed: Filed = serde_json::from_slice(&bytes).map_err(|_| Error::Rejected)?;
    reports::id_from_hex(&filed.report_id).ok_or(Error::Rejected)
}

// 429 means rejection before execution. No other error, including an ambiguous
// connection loss after a mutating operation, permits a blind transport retry.
fn retry_busy<T>(
    waits: &[u64],
    operation: impl FnMut() -> Result<T, Error>,
    wait: impl FnMut(Duration),
) -> Result<T, Error> {
    retry_on(waits, |why| matches!(why, Error::Busy), operation, wait)
}

// A report's part is the one exchange sent again without an answer as well
// (`put_report_part`): Central answers a part it already holds with 409, which
// counts as sent, and takes one only at its announced length and SHA-256, so a
// second send never files anything twice. And a 429 Central gives before it
// reads the body can reach this side as a broken connection while the body is
// still going out, which is no answer at all.
fn retry_on<T>(
    waits: &[u64],
    again: impl Fn(&Error) -> bool,
    mut operation: impl FnMut() -> Result<T, Error>,
    mut wait: impl FnMut(Duration),
) -> Result<T, Error> {
    for &millis in waits {
        match operation() {
            Err(why) if again(&why) => wait(Duration::from_millis(millis)),
            result => return result,
        }
    }
    operation()
}

pub(crate) fn agent(https_only: bool) -> ureq::Agent {
    agent_for(https_only, Duration::from_secs(10))
}

/// [`agent`]'s strict settings, taking at most `total` for one exchange.
fn agent_for(https_only: bool, total: Duration) -> ureq::Agent {
    let plain = ureq::Agent::config_builder();
    #[cfg(target_arch = "wasm32")]
    let plain = plain.middleware(crate::page::Page { https_only, total });
    #[cfg(not(target_arch = "wasm32"))]
    let plain = plain.tls_config(
        ureq::tls::TlsConfig::builder()
            .root_certs(ureq::tls::RootCerts::WebPki)
            .disable_verification(false)
            .build(),
    );
    plain
        .https_only(https_only)
        .proxy(None)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(total))
        .timeout_connect(Some(Duration::from_secs(3)))
        .timeout_recv_body(Some(Duration::from_secs(5)))
        .build()
        .new_agent()
}

/// How far a `Date` header is ahead of `now`, in milliseconds.
fn offset_of(date: &str, now: SystemTime) -> Option<i64> {
    let theirs = httpdate::parse_http_date(date).ok()?;
    let (ahead, by) = match theirs.duration_since(now) {
        Ok(by) => (true, by),
        Err(behind) => (false, behind.duration()),
    };
    let by = i64::try_from(by.as_millis()).ok()?;
    Some(if ahead { by } else { -by })
}

/// What a status says went wrong; `None` for a `200`.
pub(crate) const fn status_error(status: u16) -> Option<Error> {
    match status {
        200 => None,
        403 => Some(Error::TermsRequired),
        central_api::UPDATE_REQUIRED_STATUS => Some(Error::UpdateRequired),
        409 => Some(Error::Conflict),
        429 => Some(Error::Busy),
        500..=599 => Some(Error::Unavailable),
        _ => Some(Error::Rejected),
    }
}

pub(crate) fn decode_response<T: serde::de::DeserializeOwned>(
    response: ureq::http::Response<ureq::Body>,
) -> Result<T, Error> {
    central_api::decode(&answer_of(response)?)
}

/// The JSON body of a `200`, bounded.
fn answer_of(mut response: ureq::http::Response<ureq::Body>) -> Result<Zeroizing<Vec<u8>>, Error> {
    if let Some(error) = status_error(response.status().as_u16()) {
        return Err(error);
    }
    if response
        .headers()
        .get("Content-Type")
        .and_then(|v| v.to_str().ok())
        != Some("application/json")
    {
        return Err(Error::Rejected);
    }
    let mut bytes = Zeroizing::new(Vec::new());
    response
        .body_mut()
        .as_reader()
        .take((central_api::MAX_WIRE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::Unavailable)?;
    Ok(bytes)
}

#[cfg(feature = "client")]
impl central_client::Transport for CentralHttp {
    fn endpoint(&self) -> &Endpoint {
        &self.endpoint
    }
    fn exchange(&self, request: &Request, bearer: Option<Bearer<'_>>) -> Result<Response, Error> {
        Self::exchange(self, request, bearer)
    }
    fn upload(
        &self,
        path: &'static str,
        media_type: &'static str,
        file: &[u8],
        bearer: Bearer<'_>,
    ) -> Result<Vec<u8>, Error> {
        /// Central reads the file for up to 20 seconds and converts it before
        /// it answers, 50 in all; an ordinary exchange has 10.
        const TOTAL: Duration = Duration::from_secs(60);
        let response = self
            .agent
            .put(format!("{}{path}", self.endpoint.origin()))
            .config()
            .timeout_global(Some(TOTAL))
            .timeout_recv_response(Some(TOTAL))
            .build()
            .header("Content-Type", media_type)
            .header(central_api::PROTOCOL_HEADER, central_api::PROTOCOL_VERSION)
            .header("Authorization", bearer.header().as_str())
            .send(file)
            .map_err(|_| Error::Unavailable)?;
        // Never asked twice: every upload counts against the account.
        Ok(answer_of(response)?.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_date_header_says_how_wrong_this_computer_s_clock_is() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_hours(20_819 * 24);
        let date = "Fri, 01 Jan 2027 00:00:00 GMT";
        assert_eq!(offset_of(date, now), Some(0));
        let day = Duration::from_hours(24);
        assert_eq!(offset_of(date, now + day), Some(-86_400_000));
        assert_eq!(offset_of(date, now - day), Some(86_400_000));
        assert_eq!(offset_of("yesterday", now), None);
    }

    #[test]
    fn only_explicit_preexecution_capacity_rejections_are_retried() {
        let mut attempts = 0;
        let mut waits = Vec::new();
        let result = retry_busy(
            &[100, 250, 700],
            || {
                attempts += 1;
                if attempts < 3 {
                    Err(Error::Busy)
                } else {
                    Ok(())
                }
            },
            |delay| waits.push(delay),
        );
        assert!(result.is_ok());
        assert_eq!(attempts, 3);
        assert_eq!(
            waits,
            [Duration::from_millis(100), Duration::from_millis(250)]
        );
        attempts = 0;
        assert!(matches!(
            retry_busy::<()>(
                &[100, 250, 700],
                || {
                    attempts += 1;
                    Err(Error::Unavailable)
                },
                |_| panic!("ambiguous writes must not retry")
            ),
            Err(Error::Unavailable)
        ));
        assert_eq!(attempts, 1);
        attempts = 0;
        let mut waited = Duration::ZERO;
        assert!(matches!(
            retry_busy::<()>(
                &[100, 250, 700],
                || {
                    attempts += 1;
                    Err(Error::Busy)
                },
                |delay| waited += delay
            ),
            Err(Error::Busy)
        ));
        assert_eq!(attempts, 4);
        assert!(
            waited > Duration::from_secs(1),
            "the last attempt crosses the server's one-second rate window"
        );
        // The legacy sign-in's waits: none, so its password crosses once.
        attempts = 0;
        assert!(matches!(
            retry_busy::<()>(
                &[],
                || {
                    attempts += 1;
                    Err(Error::Busy)
                },
                |_| panic!("a legacy sign-in is not retried")
            ),
            Err(Error::Busy)
        ));
        assert_eq!(attempts, 1);
    }

    /// A part is sent again without an answer too, and its waits outlast
    /// one upload holding Central's slot; a refusal is not sent again.
    #[test]
    fn a_part_is_sent_again_until_it_gets_an_answer() {
        assert!(
            u128::from(PART_WAITS.iter().sum::<u64>()) > UPLOAD_TIME.as_millis(),
            "the waits outlast an upload that holds the slot"
        );
        let again = |why: &Error| matches!(why, Error::Busy | Error::Unavailable);
        let mut attempts = 0;
        let result = retry_on(
            &PART_WAITS,
            again,
            || {
                attempts += 1;
                match attempts {
                    1 => Err(Error::Unavailable),
                    2 => Err(Error::Busy),
                    _ => Ok(()),
                }
            },
            |_| {},
        );
        assert!(result.is_ok());
        assert_eq!(attempts, 3);
        attempts = 0;
        assert!(matches!(
            retry_on::<()>(
                &PART_WAITS,
                again,
                || {
                    attempts += 1;
                    Err(Error::Rejected)
                },
                |_| panic!("a refused part is not sent again"),
            ),
            Err(Error::Rejected)
        ));
        assert_eq!(attempts, 1);
    }
}
