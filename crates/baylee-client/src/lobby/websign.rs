//! Signing in from the browser client
//! (`docs/history/2026-12-30-proposals/browser-sign-in.md`).
//!
//! The page is served by its gateway and plays there. A player signs in on
//! baylee.app: the press here leaves the page, and `web/boot.js` meets the
//! player when they come back, trades the code for the gateway's session and
//! starts the client. From then on the gateway's cookie stands for the sign-in
//! and no script can read it: this module asks for a bearer with it, at the
//! start and as often as the native client asks Central (`header`'s
//! `keep_the_bearer`).
#![forbid(unsafe_code)]

use super::front::{FrontPress, faces, keys, terms::TermsReply};
use super::{LobbyEvent, LobbyState, Mailbox, Press, Reply};
use crate::shellkit::controls::{Kit, Live};
use crate::shellkit::surfaces;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::webpage::{self, Resumed, SignIn};
use bevy::prelude::*;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use wasm_bindgen::JsValue;
use zeroize::{Zeroize as _, Zeroizing};

/// How soon a refresh that got no answer is tried again, in seconds.
const RETRY_SECS: u64 = 15;

/// Where `web/boot.js` leaves what became of a code it brought back.
const CAME_BACK: &str = "bayleeSignIn";

/// What the lobby of a browser client knows of its sign-in.
#[derive(Default)]
pub(super) struct Web {
    /// A gateway served this page: it is the only one the page can reach.
    pub(super) page: bool,
    /// What that gateway said of a browser's sign-in, once it has said it:
    /// `None` too where it takes no account of Central's at all.
    offers: Option<bool>,
    /// The session was asked for since the page started.
    asked: bool,
    /// The sign-in went on with another holder of the cookie, and a table this
    /// player sits at has not been told.
    pub(super) elsewhere: bool,
    /// A question to the gateway is out. One at a time: each answer brings the
    /// cookie's next value, and two under way would race for the last word.
    asking: Arc<AtomicBool>,
}

/// Why the session is asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Why {
    /// The page started: is anyone signed in?
    Start,
    /// The bearer held is refused.
    Lost,
    /// Time to carry the session on, while the bearer still works.
    Refresh,
}

impl Web {
    /// Of a page a gateway served, or one it did not (`trunk serve`).
    pub(super) fn new(page: bool) -> Self {
        Self {
            page,
            ..Self::default()
        }
    }
}

/// At the start of a page its gateway served: that gateway is chosen already.
pub(super) fn enter(
    mut state: ResMut<LobbyState>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mailbox: Res<Mailbox>,
) {
    if state.web.page {
        super::keyboard::choose_gateway(&mut state, &mut prefs, &mailbox, 0);
    }
}

/// What `GET /auth/config` said: whether accounts come in here, and whether a
/// page may bring one.
pub(super) fn told(state: &mut LobbyState, central: bool, web_sign_in: bool) {
    state.web.offers = central.then_some(web_sign_in);
}

/// Asks once for the session a reload or the way back from baylee.app left.
pub(super) fn settle(state: &mut LobbyState, mailbox: &Mailbox) {
    if super::central::here()
        || state.web.asked
        || state.web.offers.is_none()
        || state.lobby.token().is_some()
    {
        return;
    }
    state.web.asked = true;
    let lang = state.lobby.lang();
    match came_back().as_deref() {
        None | Some("in") if state.web.offers == Some(true) => resume(state, mailbox, Why::Start),
        None | Some("in") => {}
        Some("later") => state
            .lobby
            .tell_refusal(Phrase::CentralAdmissionUnavailable, &[]),
        Some("stale") => state.lobby.tell_refusal(Phrase::WebSignInStale, &[]),
        // The gateway's own words for an account it turned away.
        Some(said) => {
            let said = baylee_protocol::refusal::Refusal::read(said.as_bytes()).map_or_else(
                || Phrase::CentralAdmissionRefused.text(lang).to_string(),
                |said| baylee_client_core::refusal::say(&said, lang),
            );
            state.lobby.apply(LobbyEvent::Failed(said));
        }
    }
}

/// What `boot.js` made of a code, read once.
fn came_back() -> Option<String> {
    let window = web_sys::window()?;
    let key = JsValue::from_str(CAME_BACK);
    let said = web_sys::js_sys::Reflect::get(&window, &key)
        .ok()?
        .as_string()?;
    let _ = web_sys::js_sys::Reflect::delete_property(&window, &key);
    Some(said)
}

/// Asks the gateway for the bearer of the browser's session. With one held this
/// carries the session on; without one it finds out whether anyone is signed
/// in.
pub(super) fn resume(state: &LobbyState, mailbox: &Mailbox, why: Why) {
    // A page that holds the account asks its worker, never a cookie.
    if super::central::here() {
        return;
    }
    let asking = Arc::clone(&state.web.asking);
    if asking.swap(true, Ordering::AcqRel) {
        return;
    }
    let held = state.lobby.token().map(str::to_owned);
    let came_in = came_in_now(state);
    let epoch = state.gateway_epoch;
    let lang = state.lobby.lang();
    let me = format!("{}/me", state.gateway.trim_end_matches('/'));
    let box_ = Arc::clone(&mailbox.0);
    crate::transport::fetch(request(state, "resume"), move |answer| {
        asking.store(false, Ordering::Release);
        let answer = answer.ok();
        let said = webpage::resumed(
            answer.as_ref().map(|a| (a.status, a.bytes.as_slice())),
            lang,
        );
        if let Resumed::In { token, .. } = &said {
            use_at_once(me, token);
        }
        if let Ok(mut messages) = box_.lock() {
            // The session is over for this browser while its bearer still works:
            // the player plays on and signs in when that one ends. Not so when
            // it went on elsewhere, which its player has to hear at once: the
            // cookie is gone, and with it the way to sign the other one out.
            let replies = if why == Why::Refresh && said == Resumed::Out {
                Vec::new()
            } else {
                replies(said, held, came_in, lang)
            };
            messages.extend(
                replies
                    .into_iter()
                    .map(|r| Reply::Remote(epoch, Box::new(r))),
            );
        }
    });
}

/// Comes once with the new bearer. Until somebody does, the gateway gives the
/// next cookie to whoever else brings the last one, for a page that asked twice
/// (`browser_sessions::turn`), and a page at a table may have nothing to ask for
/// minutes.
fn use_at_once(me: String, token: &str) {
    let mut request = ehttp::Request::get(me);
    request
        .headers
        .insert("Authorization", format!("Bearer {token}"));
    crate::transport::fetch(request, |_| {});
}

/// Whether this is the first question after the way back from baylee.app, whose
/// cookie the browser must have kept.
fn came_in_now(state: &LobbyState) -> bool {
    state.lobby.token().is_none()
        && web_sys::window()
            .and_then(|window| window.session_storage().ok().flatten())
            .is_some_and(|tab| {
                let key = format!("{}:in", webpage::PENDING_KEY);
                let came = tab.get_item(&key).ok().flatten().is_some();
                let _ = tab.remove_item(&key);
                came
            })
}

/// What the lobby is told. `held` is the bearer the client had when it asked.
fn replies(said: Resumed, held: Option<String>, came_in: bool, lang: Lang) -> Vec<Reply> {
    let over = |said: &str| match &held {
        Some(_) => vec![Reply::ClosedSaying(said.to_owned())],
        None => vec![Reply::Event(LobbyEvent::Failed(said.to_owned()))],
    };
    match said {
        Resumed::In {
            terms_stale: true, ..
        } => over(Phrase::WebTermsChanged.text(lang)),
        Resumed::In {
            token,
            renew_in,
            username,
            ..
        } => {
            let mut replies = Vec::new();
            if held.is_none() {
                // Read and accepted on baylee.app, before the code was given.
                replies.push(Reply::Terms(TermsReply::Stale(false)));
                replies.push(Reply::Event(LobbyEvent::LoggedIn {
                    token: token.clone(),
                    username,
                }));
                replies.push(Reply::Terms(TermsReply::CentralBound));
            }
            replies.push(Reply::Event(LobbyEvent::BearerRenewed { token, renew_in }));
            replies
        }
        Resumed::Out if came_in => over(Phrase::WebNoCookies.text(lang)),
        Resumed::Out if held.is_none() => Vec::new(),
        Resumed::Out => over(Phrase::RefusalSessionEnded.text(lang)),
        Resumed::Elsewhere => {
            let mut replies = over(Phrase::WebElsewhere.text(lang));
            // First: what follows ends this gateway's epoch.
            replies.insert(0, Reply::WebElsewhere);
            replies
        }
        Resumed::Refused(said) => over(&said),
        Resumed::Later => match held {
            Some(token) => vec![Reply::Event(LobbyEvent::BearerRenewed {
                token,
                renew_in: RETRY_SECS,
            })],
            None => over(Phrase::CentralAdmissionUnavailable.text(lang)),
        },
    }
}

/// Ends the browser's session here and at Central, and says what came of it:
/// without the gateway's word the cookie stands, and a reload would find the
/// player signed in again.
pub(super) fn sign_out(state: &LobbyState, mailbox: &Mailbox) {
    if super::central::here() {
        return;
    }
    let epoch = state.gateway_epoch;
    let box_ = Arc::clone(&mailbox.0);
    crate::transport::fetch(request(state, "logout"), move |answer| {
        let done = answer.is_ok_and(|answer| answer.status == 204);
        if let Ok(mut messages) = box_.lock() {
            messages.push(Reply::Remote(epoch, Box::new(Reply::WebSignedOut(done))));
        }
    });
}

/// The seat of a player whose sign-in went on elsewhere. The session stands, so
/// the gateway does not close it, and the player would sit on and hear of it
/// when they leave. Now the bar says it, and the way out leads to the door with
/// the same sentence.
pub(super) fn leave_the_table(
    mut state: ResMut<LobbyState>,
    host: Option<ResMut<baylee_client_table::InstalledHost>>,
) {
    if !state.web.elsewhere {
        return;
    }
    state.web.elsewhere = false;
    if let Some(mut host) = host {
        host.0.close(Phrase::WebElsewhere);
    }
}

/// The sentence for it. The sign-in on baylee.app stands, and that is said too.
pub(super) fn signed_out(state: &mut LobbyState, done: bool) {
    if done {
        state.lobby.tell(Phrase::WebSignedOut, &[]);
    } else {
        state.lobby.tell_refusal(Phrase::WebSignOutFailed, &[]);
    }
}

fn request(state: &LobbyState, what: &str) -> ehttp::Request {
    let url = format!(
        "{}/auth/browser/{what}",
        state.gateway.trim_end_matches('/')
    );
    let mut request = ehttp::Request::post(url, b"{}".to_vec());
    request.headers = ehttp::Headers::new(&[
        ("Accept", "application/json"),
        ("Content-Type", "application/json"),
    ]);
    // Left out unless asked for, and the cookie is the whole question here. No
    // other request of the client's carries it.
    request.credentials = ehttp::Credentials::SameOrigin;
    request
}

/// The press that signs in: off to baylee.app in this tab, with what the way
/// back needs kept in it.
pub(super) fn leave(state: &mut LobbyState) {
    if go(state).is_none() {
        state.lobby.tell_refusal(Phrase::WebNoCookies, &[]);
    }
}

fn go(state: &LobbyState) -> Option<()> {
    let window = web_sys::window()?;
    let tab = window.session_storage().ok().flatten()?;
    let mut entropy = Zeroizing::new([0; 64]);
    getrandom::fill(entropy.as_mut_slice()).ok()?;
    let sign_in = SignIn::new(&entropy);
    entropy.zeroize();
    let pending = sign_in.pending(web_sys::js_sys::Date::now());
    tab.set_item(webpage::PENDING_KEY, &pending).ok()?;
    let origin = crate::settings::page_origin();
    let query = window.location().search().ok()?;
    let website = webpage::website(origin.as_deref(), &query);
    // baylee.app asks its question only of a browser that comes from the gateway
    // it is about, so this request alone names the page.
    baylee_account_page::leave::for_the_website(&sign_in.address(&website, &state.gateway)).ok()
}

/// What stands in the sign-in face where the native client has its form: the
/// way to baylee.app, or the sentence that there is none yet and where there
/// is. Never a password field: a password belongs on baylee.app.
pub(super) fn door(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Vec<Entity> {
    let lang = state.lobby.lang();
    // Baylee's own page signs in at Central itself; its gateways are asked
    // for nothing but a seat.
    let offers = if super::central::here() {
        state.central_pending().then_some(true)
    } else {
        state.web.offers
    };
    let Some(offers) = offers else {
        return Vec::new();
    };
    let (glyph, label, why, press) = if offers {
        (
            '\u{f2f6}',
            Phrase::WebSignIn,
            Phrase::WebSignInWhy,
            FrontPress::WebSignIn,
        )
    } else {
        (
            '\u{f019}',
            Phrase::WebGetDesktop,
            Phrase::WebNoSignIn,
            FrontPress::GetDesktop,
        )
    };
    let why = surfaces::prose(commands, kit, why.text(lang), true);
    let live = if state.lobby.busy() {
        Live::No(Phrase::VeilTalking.text(lang))
    } else {
        Live::Yes
    };
    let way = faces::primary_submit_button(
        commands,
        kit,
        glyph,
        label.text(lang),
        live,
        None,
        (Press::Front(press), keys::stop(state, "submit")),
    );
    vec![why, way]
}
