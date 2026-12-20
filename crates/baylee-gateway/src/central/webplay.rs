//! A browser's sign-in (`docs/proposals/browser-sign-in.md`).
//!
//! The browser client is a page on this gateway's own origin. Its player signs
//! in and consents on baylee.app and comes back with a code; the page hands it
//! over with a secret only its tab had, and this redeems both at Central for an
//! ordinary gateway token. From there it is a Central session like any other
//! (`routes::admitted`). The page never sees that token: it gets a cookie no
//! script can read, which is good for one thing, a new bearer.
//!
//! **These are the only routes that read a cookie.** Every one of them first
//! holds the request to the page's own origin ([`own_page`]), so the wildcard
//! CORS answer every route gives (`cors` in `main.rs`) stays as harmless as it
//! was.
#![forbid(unsafe_code)]

use super::routes::{Admitted, Turned, admitted, allowed, bridge, checked, key_of, session_answer};
use super::{Bridge, Shared};
use crate::sessions::{self, Ended};
use axum::{
    Json, Router,
    body::Bytes,
    extract::{ConnectInfo, DefaultBodyLimit, State},
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{CACHE_CONTROL, CONTENT_TYPE, COOKIE, ORIGIN, SET_COOKIE},
    },
    response::{IntoResponse, Response},
    routing::post,
};
use baylee_account::{SignedToken, Token};
use baylee_db::browser_sessions::{self, Digest, Turned as Cookie};
use baylee_protocol::refusal::{CONTINUED_ELSEWHERE, Refusal};
use central_crypto::jwt::Purpose;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use std::{net::SocketAddr, sync::Arc, sync::atomic::Ordering, time::Duration};
use zeroize::{Zeroize, Zeroizing};

mod door;
pub(crate) use door::Door;

/// What this asks Central. The pinned `central_api::wire` does not have these
/// operations yet; they are spelled here as its `Request` will spell them, and
/// go when the pin moves.
#[derive(Serialize)]
#[serde(tag = "operation")]
enum Ask<'a> {
    /// A code and its verifier for a session.
    #[serde(rename = "web_play_redeem")]
    Redeem { code: &'a Token, verifier: &'a [u8] },
    /// A later token of a session this gateway holds.
    #[serde(rename = "web_play_refresh")]
    Refresh { sid: &'a str },
    /// The player signed out here.
    #[serde(rename = "web_play_end")]
    End { sid: &'a str },
}

/// What Central answers, as its `Response` will spell it.
#[derive(Deserialize)]
#[serde(tag = "result", deny_unknown_fields)]
enum Said {
    #[serde(rename = "web_play_session")]
    Session {
        /// An ordinary gateway token for this gateway.
        token: SignedToken,
        #[serde(rename = "expires_at")]
        _expires_at: i64,
        /// The end no refresh moves, Unix seconds.
        ends_at: i64,
    },
    #[serde(rename = "done")]
    Done,
}

/// How often Central is asked whether it serves a browser's sign-in, while it
/// answers.
const LOOK_EVERY: Duration = Duration::from_secs(300);
/// The longest wait between two questions nobody answered.
const LOOK_AT_MOST: Duration = Duration::from_secs(3600);
/// How soon a link that is new, or has not caught up yet, is looked at again.
const LOOK_FOR_A_LINK: Duration = Duration::from_secs(1);

/// The wait after `unanswered` questions in a row got no answer.
fn next_look(unanswered: u32) -> Duration {
    LOOK_EVERY
        .saturating_mul(1 << unanswered.min(10))
        .min(LOOK_AT_MOST)
}

/// Keeps asking, for the life of the process, with whichever link is in use. A
/// task of its own, and only once the link has caught up: nothing a sign-in
/// waits for ever waits for this.
pub(crate) fn spawn(state: Shared) {
    tokio::spawn(async move {
        let mut asked: std::sync::Weak<Bridge> = std::sync::Weak::new();
        let mut due = tokio::time::Instant::now();
        let mut unanswered = 0;
        loop {
            let link = state.central.get().filter(|b| b.trust.is_ready());
            if let Some(bridge) = link {
                let known = std::ptr::eq(asked.as_ptr(), Arc::as_ptr(&bridge));
                if !known || tokio::time::Instant::now() >= due {
                    asked = Arc::downgrade(&bridge);
                    unanswered = if bridge.look_for_web_play().await {
                        0
                    } else {
                        unanswered + 1
                    };
                    due = tokio::time::Instant::now() + next_look(unanswered);
                }
            }
            tokio::time::sleep(LOOK_FOR_A_LINK).await;
        }
    });
}

impl Bridge {
    /// Asks Central whether it serves a browser's sign-in to this link: ending
    /// a session nobody has is `Done` there, and an operation a Central does
    /// not know, or does not offer, is refused. `false` when there was no
    /// answer, which changes nothing.
    async fn look_for_web_play(&self) -> bool {
        let Ok(nobody) = random::<16>() else {
            return false;
        };
        let sid = hex(&nobody);
        let serves = match self
            .ask::<_, Said>(&Ask::End { sid: &sid }, &self.credential)
            .await
        {
            Ok(Said::Done) => true,
            Ok(Said::Session { .. }) | Err(StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) => {
                false
            }
            Err(_) => return false,
        };
        if self.web_play.swap(serves, Ordering::AcqRel) != serves {
            tracing::info!(serves, "Baylee Central and a browser's sign-in here");
        }
        true
    }

    /// A later token of a session this gateway holds.
    async fn refreshed(&self, sid: &str) -> Result<SignedToken, StatusCode> {
        let said = self.ask(&Ask::Refresh { sid }, &self.credential).await?;
        session(said).map(|(token, _)| token)
    }

    /// A code's session. On a place of its own and asked once: whoever sends
    /// codes is a stranger until Central says otherwise ([`door`]).
    async fn redeem(
        &self,
        door: &Door,
        code: &Token,
        verifier: &[u8],
    ) -> Result<(SignedToken, i64), StatusCode> {
        let _place = door.place().await.ok_or(StatusCode::TOO_MANY_REQUESTS)?;
        let asked = Ask::Redeem { code, verifier };
        let said = self.transport.once(&asked, &self.credential).await;
        session(said.map_err(super::status_of)?)
    }

    /// Ends a session at Central, away from any request. One that cannot be
    /// told lapses there: nothing refreshes it any more.
    fn end_web_play(self: &Arc<Self>, sid: String) {
        let bridge = Arc::clone(self);
        tokio::spawn(async move {
            let asked = Ask::End { sid: &sid };
            if let Err(status) = bridge.ask::<_, Said>(&asked, &bridge.credential).await {
                tracing::debug!(%status, "Central did not take a browser's sign-out");
            }
        });
    }
}

/// The session in an answer, and its end.
fn session(said: Said) -> Result<(SignedToken, i64), StatusCode> {
    match said {
        Said::Session { token, ends_at, .. } => Ok((token, ends_at)),
        Said::Done => Err(StatusCode::SERVICE_UNAVAILABLE),
    }
}

impl super::Link {
    /// Whether a page of this gateway can sign in (`GET /auth/config`).
    pub(crate) fn web_sign_in(&self) -> bool {
        self.get()
            .is_some_and(|bridge| bridge.web_play.load(Ordering::Acquire))
    }
}

/// The cookie's name on an `https` origin: `__Host-` makes a browser refuse it
/// from any other host, the gateway's neighbours under one domain included.
const NAME: &str = "__Host-baylee-play";
/// Its name on a development gateway's loopback `http` origin, where a browser
/// takes neither that prefix nor `Secure`.
const LOOPBACK_NAME: &str = "baylee-play";

/// How old a session's token must be before a page's request asks Central for
/// a later one.
const REFRESH_AFTER_SECS: i64 = 60;

/// A request from this gateway's own page.
#[derive(Clone, Copy)]
struct Page {
    https: bool,
}

/// Holds a request to the page's own origin: exactly one `Origin`, one of this
/// gateway's, the browser's own word that the request stayed within it, and a
/// body no form can send. Every browser with `WebGPU` sends all three.
fn own_page(bridge: &Bridge, headers: &HeaderMap) -> Result<Page, StatusCode> {
    let origin = only(headers, &ORIGIN).ok_or(StatusCode::FORBIDDEN)?;
    if !bridge.trust.is_own(origin)
        || only(headers, "sec-fetch-site") != Some("same-origin")
        || only(headers, &CONTENT_TYPE) != Some("application/json")
    {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(Page {
        https: origin.starts_with("https://"),
    })
}

/// The header's one value; none when it is absent, repeated or not text.
fn only(headers: &HeaderMap, name: impl axum::http::header::AsHeaderName) -> Option<&str> {
    let mut all = headers.get_all(name).iter();
    let value = all.next()?.to_str().ok()?;
    all.next().is_none().then_some(value)
}

fn random<const N: usize>() -> Result<[u8; N], StatusCode> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(bytes)
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

fn unhex(text: &str) -> Option<[u8; 32]> {
    let digit = |byte: u8| match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    };
    let text: &[u8; 64] = text.as_bytes().try_into().ok()?;
    let mut bytes = [0; 32];
    for (byte, pair) in bytes.iter_mut().zip(text.as_chunks::<2>().0) {
        *byte = digit(pair[0])? << 4 | digit(pair[1])?;
    }
    Some(bytes)
}

/// What the cookie holds: which session, and the secret good for one use.
#[derive(Clone)]
struct Held {
    id: [u8; 32],
    secret: [u8; 32],
}

/// What the next secret of every cookie is made with: drawn when the gateway
/// starts and kept nowhere, so the database alone names no cookie.
pub(crate) struct NextKey([u8; 32]);

impl NextKey {
    /// A new one; `None` when the system has no randomness to give.
    pub(crate) fn new() -> Option<Self> {
        random().ok().map(Self)
    }
}

impl Drop for NextKey {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.id.zeroize();
        self.secret.zeroize();
    }
}

impl Held {
    fn new() -> Result<Self, StatusCode> {
        Ok(Self {
            id: random()?,
            secret: random()?,
        })
    }

    /// What this becomes at turn `turns`. Made from the secret it replaces and
    /// not drawn anew, so that two who bring that one at once are given the
    /// same (`browser_sessions::turn`); nobody without `key` can work it out.
    fn next(&self, key: &NextKey, turns: i64) -> Self {
        let mut hash = Sha256::new();
        hash.update(key.0);
        hash.update(self.secret);
        hash.update(turns.to_be_bytes());
        Self {
            id: self.id,
            secret: hash.finalize().into(),
        }
    }

    /// The cookie of this page's name, when there is exactly one and it is well
    /// formed.
    fn read(page: Page, headers: &HeaderMap) -> Option<Self> {
        let mut all = headers
            .get_all(COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .filter(|(name, _)| *name == page.name())
            .map(|(_, value)| value);
        let value = all.next()?;
        if all.next().is_some() {
            return None;
        }
        let (id, secret) = value.split_at_checked(64)?;
        Some(Self {
            id: unhex(id)?,
            secret: unhex(secret)?,
        })
    }

    fn id_digest(&self) -> Digest {
        Sha256::digest(self.id).into()
    }

    fn secret_digest(&self) -> Digest {
        Sha256::digest(self.secret).into()
    }
}

impl Page {
    const fn name(self) -> &'static str {
        if self.https { NAME } else { LOOPBACK_NAME }
    }

    /// `Set-Cookie` for `held`, or the end of the cookie.
    fn cookie(self, held: Option<&Held>, seconds: i64) -> Option<HeaderValue> {
        let value = held.map_or_else(
            || Zeroizing::new(String::new()),
            |held| Zeroizing::new(hex(&held.id) + &hex(&held.secret)),
        );
        let secure = if self.https { "; Secure" } else { "" };
        let mut header = HeaderValue::from_str(&format!(
            "{}={}; Path=/; HttpOnly; SameSite=Strict; Max-Age={}{secure}",
            self.name(),
            value.as_str(),
            seconds.max(0),
        ))
        .ok()?;
        header.set_sensitive(true);
        Some(header)
    }

    /// `answer`, with the cookie it leaves the browser with.
    fn answer(self, answer: impl IntoResponse, held: Option<&Held>, seconds: i64) -> Response {
        let mut answer = answer.into_response();
        let headers = answer.headers_mut();
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
        if let Some(cookie) = self.cookie(held, seconds) {
            headers.insert(SET_COOKIE, cookie);
        }
        answer
    }

    /// The session is over, and the cookie with it.
    fn over(self) -> Response {
        self.answer(StatusCode::UNAUTHORIZED, None, 0)
    }
}

/// What the page sends with a code: both as 64 hexadecimal digits, where
/// Central's own wire carries bytes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SignIn {
    code: String,
    verifier: String,
}

/// `POST /auth/browser/login`: a code from baylee.app, redeemed.
///
/// @route POST /auth/browser/login
/// @scope public
/// @operation-id `browser_login`
/// @summary Sign in from the browser client
/// @description Trades the code Baylee Central's website sent the browser back
/// with, and the verifier the page made before it left, for a session at this
/// gateway. Answers no bearer: it sets a cookie no script can read, and
/// `POST /auth/browser/resume` answers the bearer. Only for the page this
/// gateway itself serves: the request must carry its `Origin` and
/// `Sec-Fetch-Site: same-origin`. A code is good once, for a minute, and one
/// answered `429` was not used.
/// @tag Central
/// @security none
/// @body `$BrowserSignIn`
/// @return 204: "Signed in; the cookie is set"
/// @return 400: "The body is no code and verifier"
/// @return 401: "The code is spent, has run out or is not this gateway's, or the verifier is not its"
/// @return 403: `$RefusalBody` "The account is banned here: `banned`. Bare: not this gateway's own page, or this gateway takes no Central account"
/// @return 429: "Too many codes at this moment: bring it again in a second, it was not used"
/// @return 503: "No Baylee Central is configured, it cannot be reached or it offers no browser's sign-in to this gateway, the database is unavailable, or the account is new here and this gateway's registration is not open"
async fn login(
    State(state): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    match redeemed(&state, addr, &headers, &body).await {
        Ok(answer) => answer,
        Err(turned) => turned.into_response(),
    }
}

async fn redeemed(
    state: &Shared,
    addr: SocketAddr,
    headers: &HeaderMap,
    body: &[u8],
) -> Result<Response, Turned> {
    let bridge = bridge(state)?;
    let page = own_page(&bridge, headers)?;
    if !state.auth_mode.current().central() {
        return Err(StatusCode::FORBIDDEN.into());
    }
    if !bridge.web_play.load(Ordering::Acquire) {
        return Err(StatusCode::SERVICE_UNAVAILABLE.into());
    }
    let sign_in: SignIn = serde_json::from_slice(body).map_err(|_| StatusCode::BAD_REQUEST)?;
    let read = |text: &str| {
        unhex(text)
            .map(Zeroizing::new)
            .ok_or(StatusCode::BAD_REQUEST)
    };
    let code = Token::from_secret_bytes(read(&sign_in.code)?);
    let verifier = read(&sign_in.verifier)?;
    let proxies = &state.trusted_proxies;
    let named = !crate::client_address(proxies, addr.ip(), headers)
        .to_canonical()
        .is_loopback();
    let caller = door::Caller {
        address: named.then(|| crate::rate_limit_ip(proxies, addr.ip(), headers)),
        network: named
            .then(|| crate::rate_limit_network(proxies, addr.ip(), headers))
            .flatten(),
    };
    if !state.code_door.opens(&caller) {
        return Err(StatusCode::TOO_MANY_REQUESTS.into());
    }
    let redeemed = bridge.redeem(&state.code_door, &code, &*verifier).await;
    if matches!(redeemed, Err(StatusCode::UNAUTHORIZED)) {
        state.code_door.was_bad(&caller);
    }
    let (token, ends_at) = redeemed?;
    let claims = checked(&bridge, token.expose()).await?;
    if claims.purpose != Purpose::Admit {
        return Err(StatusCode::UNAUTHORIZED.into());
    }
    let entered = match admitted(state, &bridge, &claims).await {
        Ok(entered) => entered,
        Err(turned) => {
            bridge.end_web_play(claims.sid.clone());
            return Err(turned);
        }
    };
    let held = Held::new()?;
    if let Err(error) = browser_sessions::keep(
        &state.db,
        &held.id_digest(),
        &held.secret_digest(),
        entered.live.account(),
        &claims.sid,
        ends_at,
    )
    .await
    {
        tracing::warn!("a browser's sign-in could not be kept: {error:#}");
        state.sessions.end(entered.live.key(), Ended::SignedOut);
        bridge.end_web_play(claims.sid.clone());
        return Err(StatusCode::SERVICE_UNAVAILABLE.into());
    }
    let seconds = ends_at - sessions::now();
    Ok(page.answer(StatusCode::NO_CONTENT, Some(&held), seconds))
}

/// `POST /auth/browser/resume`: a bearer for the browser's session.
///
/// @route POST /auth/browser/resume
/// @scope public
/// @operation-id `browser_resume`
/// @summary Carry a browser's session on
/// @description Answers a new bearer for the session the cookie stands for, as
/// a sign-in does, and replaces the cookie. The page asks when it starts and
/// every ten minutes; the gateway then asks Baylee Central whether the session
/// still stands, at most once a minute. The cookie's value is good once; the
/// one before it is taken too, for an answer that was lost, and brings the
/// same next value to two who ask at once, until the first bearer is used.
/// Whoever comes with an older one is told so (`continued_elsewhere`) and signs
/// in again, while the session goes on. Only for the page this gateway itself
/// serves.
/// @tag Central
/// @security none
/// @return 200: `$CentralSession` "The session"
/// @return 401: `$RefusalBody` "The cookie was already replaced: `continued_elsewhere`. Bare: no cookie, or its session is over. Either way the cookie is taken away"
/// @return 403: `$RefusalBody` "The account is banned here: `banned`. Bare: not this gateway's own page"
/// @return 429: "Too many requests from this address"
/// @return 503: "Baylee Central or the database cannot be reached; ask again"
async fn resume(
    State(state): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    let (bridge, page) = match guarded(&state, &headers) {
        Ok(guarded) => guarded,
        Err(status) => return status.into_response(),
    };
    if !super::routes::within_budget(&state, addr, &headers) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Some(held) = Held::read(page, &headers) else {
        return page.over();
    };
    let after = |turns| held.next(&state.next_cookie, turns);
    let turned = browser_sessions::turn(
        &state.db,
        &held.id_digest(),
        &held.secret_digest(),
        |turns| after(turns).secret_digest(),
        |sid| !state.sessions.heard(&key_of(sid)),
    )
    .await;
    let (next, sid, account, ends_at) = match turned {
        Ok(Cookie::Good {
            turns,
            sid,
            account,
            ends_at,
        }) => (after(turns), sid, account, ends_at),
        Ok(Cookie::Unknown) => return page.over(),
        // Only this holder signs in again. A browser that crashed may have
        // kept a cookie from minutes before, and its player is at a table. But
        // it may as well be the player whose cookie somebody copied, and with
        // the cookie goes the way to sign that one out: so they are told.
        Ok(Cookie::Stale) => {
            tracing::info!("a browser came back with a cookie that was already replaced");
            let elsewhere = Refusal::new(CONTINUED_ELSEWHERE);
            let said = (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({ "refusal": elsewhere })),
            );
            return page.answer(said, None, 0);
        }
        Err(error) => {
            tracing::warn!("a browser's session could not be read: {error:#}");
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
    };
    let seconds = ends_at - sessions::now();
    match carried(&state, &bridge, &sid, &account).await {
        // Signed out while Central was asked: what that ended stays ended.
        Ok(_) if !stands(&state, &held).await => {
            state.sessions.end(&key_of(&sid), Ended::SignedOut);
            page.over()
        }
        Ok(entered) => match session_answer(&state, &entered) {
            Ok(answer) => page.answer(Json(answer), Some(&next), seconds),
            Err(_) => page.over(),
        },
        // The secret has turned, so the page needs the next one whatever the
        // answer; only a session that is over takes the cookie away.
        Err(refused) => {
            let refused = refused.into_response();
            if refused.status() != StatusCode::UNAUTHORIZED {
                return page.answer(refused, Some(&next), seconds);
            }
            state.sessions.end(&key_of(&sid), Ended::Revoked);
            let _ = browser_sessions::end(&state.db, &held.id_digest()).await;
            page.over()
        }
    }
}

/// Whether the cookie's row is still there; a database that cannot say does not
/// sign anyone out.
async fn stands(state: &Shared, held: &Held) -> bool {
    browser_sessions::stands(&state.db, &held.id_digest())
        .await
        .unwrap_or(true)
}

/// The session `sid` of `account`, asked after at Central when its token is not
/// fresh or this gateway does not hold it, as after a restart. While Central
/// cannot answer, a session held here goes on to the end of its token.
async fn carried(
    state: &Shared,
    bridge: &Arc<Bridge>,
    sid: &str,
    account: &str,
) -> Result<Admitted, Turned> {
    let now = sessions::now();
    let held = state.sessions.get(&key_of(sid), now);
    let fresh = held
        .as_ref()
        .and_then(|live| live.signed())
        .is_some_and(|signed| now - signed.token_at() < REFRESH_AFTER_SECS);
    if !fresh {
        match bridge.refreshed(sid).await {
            Ok(token) => {
                let claims = checked(bridge, token.expose()).await?;
                if claims.sid != sid || claims.purpose != Purpose::Admit {
                    return Err(StatusCode::UNAUTHORIZED.into());
                }
                let entered = admitted(state, bridge, &claims).await?;
                if entered.live.account() != account {
                    return Err(StatusCode::UNAUTHORIZED.into());
                }
                return Ok(entered);
            }
            // Over, or Central has new terms to accept, which happens where the
            // player signs in.
            Err(StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) => {
                return Err(StatusCode::UNAUTHORIZED.into());
            }
            Err(status) if held.is_none() => return Err(status.into()),
            Err(_) => {}
        }
    }
    let live = held.ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let account = allowed(state, account).await?;
    Ok(Admitted { live, account })
}

fn guarded(state: &Shared, headers: &HeaderMap) -> Result<(Arc<Bridge>, Page), StatusCode> {
    let bridge = bridge(state)?;
    let page = own_page(&bridge, headers)?;
    Ok((bridge, page))
}

/// `POST /auth/browser/logout`: the browser's session ended.
///
/// @route POST /auth/browser/logout
/// @scope public
/// @operation-id `browser_logout`
/// @summary Sign out in the browser client
/// @description Ends the session the cookie stands for, here and at Baylee
/// Central, and takes the cookie away, one whose value was already replaced
/// included: a player whose cookie was copied ends the copy with it. A cookie
/// that stands for nothing is answered the same. The player's sign-in on baylee.app is not touched. Only
/// for the page this gateway itself serves.
/// @tag Central
/// @security none
/// @return 204: "Signed out"
/// @return 403: "Not this gateway's own page"
/// @return 503: "No Baylee Central is configured, or the database is unavailable"
async fn logout(State(state): State<Shared>, headers: HeaderMap) -> Response {
    let (bridge, page) = match guarded(&state, &headers) {
        Ok(guarded) => guarded,
        Err(status) => return status.into_response(),
    };
    if let Some(held) = Held::read(page, &headers) {
        match browser_sessions::end(&state.db, &held.id_digest()).await {
            Ok(Some(sid)) => {
                state.sessions.end(&key_of(&sid), Ended::SignedOut);
                bridge.end_web_play(sid);
            }
            Ok(None) => {}
            Err(error) => {
                tracing::warn!("a browser's sign-out could not be written: {error:#}");
                return StatusCode::SERVICE_UNAVAILABLE.into_response();
            }
        }
    }
    page.answer(StatusCode::NO_CONTENT, None, 0)
}

/// The browser client's three routes.
///
/// @openapi
/// ```yaml
/// components:
///   schemas:
///     BrowserSignIn:
///       type: object
///       description: 'The code baylee.app sent the browser back with, and the page''s own secret.'
///       additionalProperties: false
///       properties:
///         code:
///           type: string
///           description: 'The code from the page''s address: 64 lowercase hex characters.'
///         verifier:
///           type: string
///           description: 'The secret whose SHA-256 the page sent to baylee.app: 64 lowercase hex characters.'
///       required: [code, verifier]
/// ```
pub(super) fn router() -> Router<Shared> {
    Router::new()
        .route("/auth/browser/login", post(login))
        .route("/auth/browser/resume", post(resume))
        .route("/auth/browser/logout", post(logout))
        .layer(DefaultBodyLimit::max(1024))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: Page = Page { https: true };

    fn cookies(values: &[&str]) -> HeaderMap {
        values
            .iter()
            .map(|value| (COOKIE, HeaderValue::from_str(value).unwrap()))
            .collect()
    }

    fn value(id: char, secret: char) -> String {
        std::iter::repeat_n(id, 64)
            .chain(std::iter::repeat_n(secret, 64))
            .collect()
    }

    #[test]
    fn only_one_well_formed_cookie_of_the_pages_own_name_is_read() {
        let good = value('a', '1');
        let named = format!("{NAME}={good}");
        let held = Held::read(PAGE, &cookies(&[&format!("other=1; {named}")])).unwrap();
        assert_eq!(hex(&held.id) + &hex(&held.secret), good);
        for refused in [
            vec![format!("{LOOPBACK_NAME}={good}")],
            vec![format!("{named}; {named}")],
            vec![named.clone(), named.clone()],
            vec![format!("{NAME}={}", &good[..127])],
            vec![format!("{NAME}={good}0")],
            vec![format!("{NAME}={}", value('A', '1'))],
            vec![format!("{NAME}=")],
            vec![],
        ] {
            let refused: Vec<&str> = refused.iter().map(String::as_str).collect();
            assert!(
                Held::read(PAGE, &cookies(&refused)).is_none(),
                "{refused:?}"
            );
        }
    }

    #[test]
    fn the_cookie_is_this_hosts_alone_and_no_scripts() {
        let held = Held::new().unwrap();
        let said = PAGE.cookie(Some(&held), 90).unwrap();
        assert!(said.is_sensitive(), "a cookie is never logged");
        let said = said.to_str().unwrap();
        assert!(said.starts_with("__Host-baylee-play="), "{said}");
        assert!(
            said.ends_with("; Path=/; HttpOnly; SameSite=Strict; Max-Age=90; Secure"),
            "{said}"
        );
        assert!(!said.contains("Domain"), "{said}");
        let gone = PAGE.cookie(None, -5).unwrap();
        assert!(gone.to_str().unwrap().contains("Max-Age=0"));
        let loopback = Page { https: false }.cookie(Some(&held), 90).unwrap();
        let loopback = loopback.to_str().unwrap();
        assert!(loopback.starts_with("baylee-play="), "{loopback}");
        assert!(!loopback.contains("Secure"), "{loopback}");
    }

    /// The operations as Central's wire spells them
    /// (`docs/proposals/browser-sign-in.md` §"The interface between Central and
    /// Baylee").
    #[test]
    fn central_is_asked_and_heard_in_its_own_spelling() {
        let code = Token::generate().unwrap();
        let asked = serde_json::to_value(Ask::Redeem {
            code: &code,
            verifier: &[7; 32],
        })
        .unwrap();
        assert_eq!(asked["operation"], "web_play_redeem");
        assert_eq!(asked["verifier"].as_array().unwrap().len(), 32);
        assert_eq!(asked["code"].as_array().unwrap().len(), 32);
        let refresh = serde_json::to_value(Ask::Refresh { sid: "s" }).unwrap();
        assert_eq!(
            refresh,
            serde_json::json!({"operation": "web_play_refresh", "sid": "s"})
        );
        let end = serde_json::to_value(Ask::End { sid: "s" }).unwrap();
        assert_eq!(end["operation"], "web_play_end");
        let said: Said = serde_json::from_str(
            r#"{"result":"web_play_session","token":"a.b.c","expires_at":1,"ends_at":2}"#,
        )
        .unwrap();
        assert!(matches!(said, Said::Session { ends_at: 2, .. }));
        assert!(matches!(
            serde_json::from_str(r#"{"result":"done"}"#).unwrap(),
            Said::Done
        ));
    }

    #[test]
    fn a_central_nobody_hears_from_is_asked_ever_less_often() {
        let waits: Vec<u64> = (0..6).map(|n| next_look(n).as_secs()).collect();
        assert_eq!(waits, [300, 600, 1200, 2400, 3600, 3600]);
        assert_eq!(next_look(u32::MAX), LOOK_AT_MOST);
    }

    /// Two who bring one secret are told one next one, and no one can tell it
    /// from the secret alone.
    #[test]
    fn the_next_secret_follows_from_the_last_and_the_gateways_key() {
        let held = Held::new().unwrap();
        let (key, other) = (NextKey::new().unwrap(), NextKey::new().unwrap());
        let next = held.next(&key, 1);
        assert_eq!(next.id, held.id);
        assert_eq!(next.secret, held.next(&key, 1).secret);
        for different in [
            held.secret,
            held.next(&key, 2).secret,
            held.next(&other, 1).secret,
            next.next(&key, 1).secret,
        ] {
            assert_ne!(next.secret, different);
        }
    }

    #[test]
    fn hex_is_read_back_and_nothing_else_is() {
        let bytes = random::<32>().unwrap();
        assert_eq!(unhex(&hex(&bytes)), Some(bytes));
        for refused in ["", "zz", &"G".repeat(64), &"a".repeat(63), &"ä".repeat(32)] {
            assert_eq!(unhex(refused), None, "{refused}");
        }
    }
}
