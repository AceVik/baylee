//! The browser client's page: what its address may say, and the half of the
//! sign-in that is worked out here
//! (`docs/history/2026-12-30-proposals/browser-sign-in.md`).
//!
//! The page is served by a gateway at its own `/play/` and plays there. An
//! address is something a stranger can hand a player, so on a served page
//! nothing in it is obeyed. Only a page off this very machine, which is how a
//! developer serves one, may name another gateway or another baylee.app.
//!
//! The way back from baylee.app is read by `web/boot.js` and not here: the code
//! is good for a minute, and it must be out of the address before anything
//! else runs.

use crate::deployment::{self, Deployment};
use crate::i18n::{Lang, Phrase};
use crate::refusal;
use baylee_protocol::refusal::{CONTINUED_ELSEWHERE, Refusal};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

/// The path there. Permanent since the first release with a browser sign-in.
pub const AUTHORIZE: &str = "/authorize";

/// Where a tab keeps its half of a sign-in while the player is on baylee.app
/// (`sessionStorage`), and `web/boot.js` looks for it.
pub const PENDING_KEY: &str = "baylee:sign-in";

/// Whether the page came off this machine: `trunk serve`, or a local stack.
#[must_use]
pub fn served_locally(origin: Option<&str>) -> bool {
    let Some(host) = origin.and_then(|origin| {
        origin
            .strip_prefix("http://")
            .or_else(|| origin.strip_prefix("https://"))
    }) else {
        return false;
    };
    // What a browser answers for an origin: a host, and a port after the last
    // colon that is not inside an IPv6 address' brackets.
    let name = match host.rsplit_once(':') {
        Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    };
    matches!(name, "localhost" | "127.0.0.1" | "[::1]")
}

/// Reads one key out of a `?a=1&b=2` query, as it is written there.
#[must_use]
pub fn query_value(query: &str, key: &str) -> Option<String> {
    query
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value.to_string())
        .filter(|value| !value.is_empty())
}

/// The gateway a developer's page was told to use (`?gateway=…`).
#[must_use]
pub fn named_gateway(origin: Option<&str>, query: &str) -> Option<String> {
    served_locally(origin)
        .then(|| query_value(query, "gateway"))
        .flatten()
}

/// Whether this is Baylee's own page, live's or staging's: its address says so. A
/// developer's stands at one of this machine, which says nothing, and is `told` where
/// Central is.
#[must_use]
pub fn own_page(origin: Option<&str>, told: bool) -> bool {
    Deployment::ALL
        .into_iter()
        .any(|known| origin == Some(known.play()))
        || told && served_locally(origin)
}

/// The gateway a page starts on: the one a developer named, or the one that served
/// it. Baylee's own page (`own`) is served by none and starts where an installed
/// client does, a developer's at the gateway of this machine.
#[must_use]
pub fn first_gateway(origin: Option<&str>, query: &str, own: bool) -> String {
    const LOCAL: &str = "http://127.0.0.1:28766";
    let served = if own {
        (!served_locally(origin)).then(|| {
            let here = deployment::of_page(origin);
            crate::lobby::gateway_list::Official::of(here).pinned
        })
    } else {
        origin
    };
    named_gateway(origin, query).unwrap_or_else(|| served.unwrap_or(LOCAL).to_string())
}

/// The website a sign-in goes to: baylee.app, staging's from a page of staging's, or
/// on a developer's page another one of this machine (`?website=…`). It is compiled
/// in: the page never takes it from a gateway's answer.
#[must_use]
pub fn website(origin: Option<&str>, query: &str) -> String {
    served_locally(origin)
        .then(|| query_value(query, "website"))
        .flatten()
        .filter(|site| served_locally(Some(site)))
        .unwrap_or_else(|| deployment::of_page(origin).site().to_string())
}

/// The page's half of one sign-in: what it keeps, and where it sends the
/// player.
pub struct SignIn {
    verifier: Zeroizing<[u8; 32]>,
    state: [u8; 32],
}

impl SignIn {
    /// From 64 random bytes.
    #[must_use]
    pub fn new(entropy: &Zeroizing<[u8; 64]>) -> Self {
        let mut verifier = Zeroizing::new([0; 32]);
        let mut state = [0; 32];
        verifier.copy_from_slice(&entropy[..32]);
        state.copy_from_slice(&entropy[32..]);
        Self { verifier, state }
    }

    /// Where the browser goes: everything in the fragment, which no server and
    /// no referrer sees.
    #[must_use]
    pub fn address(&self, website: &str, gateway: &str) -> String {
        let challenge = Sha256::digest(self.verifier.as_slice());
        format!(
            "{}{AUTHORIZE}#gateway={gateway}&challenge={}&state={}",
            website.trim_end_matches('/'),
            hex(&challenge),
            hex(&self.state)
        )
    }

    /// What the tab keeps until it is back. `now_ms` is the browser's clock.
    #[must_use]
    pub fn pending(&self, now_ms: f64) -> Zeroizing<String> {
        Zeroizing::new(format!(
            r#"{{"state":"{}","verifier":"{}","at":{now_ms:.0}}}"#,
            hex(&self.state),
            hex(self.verifier.as_slice()),
        ))
    }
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

/// What the gateway said to a page asking for its session
/// (`POST /auth/browser/resume`).
#[derive(Debug, PartialEq, Eq)]
pub enum Resumed {
    /// Signed in: the bearer, when to renew it, and who it is.
    In {
        /// The session's bearer.
        token: String,
        /// Seconds until it wants renewing.
        renew_in: u64,
        /// The account's username here, if it has one.
        username: Option<String>,
        /// Whether the gateway's terms wait to be accepted.
        terms_stale: bool,
    },
    /// Nobody is signed in, or no longer.
    Out,
    /// Whoever else holds this browser's cookie came first, and the sign-in
    /// went on there.
    Elsewhere,
    /// The gateway turned the account away, and why.
    Refused(String),
    /// Nothing was learned: no answer, or one that says to come back.
    Later,
}

/// Reads that answer; `None` for the status when none came.
#[must_use]
pub fn resumed(answer: Option<(u16, &[u8])>, lang: Lang) -> Resumed {
    #[derive(serde::Deserialize)]
    struct Session {
        token: String,
        renew_in: u64,
        #[serde(default)]
        username: Option<String>,
        #[serde(default)]
        terms_stale: bool,
    }
    let Some((status, body)) = answer else {
        return Resumed::Later;
    };
    match status {
        200 => serde_json::from_slice::<Session>(body).map_or(Resumed::Later, |said| Resumed::In {
            token: said.token,
            renew_in: said.renew_in,
            username: said.username,
            terms_stale: said.terms_stale,
        }),
        401 if Refusal::read(body).is_some_and(|said| said.code == CONTINUED_ELSEWHERE) => {
            Resumed::Elsewhere
        }
        401 => Resumed::Out,
        403 => Resumed::Refused(Refusal::read(body).map_or_else(
            || Phrase::CentralAdmissionRefused.text(lang).to_string(),
            |said| refusal::say(&said, lang),
        )),
        _ => Resumed::Later,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WEBSITE: &str = "https://baylee.app";

    /// Baylee's own page is no gateway: it starts at the live one, whoever sent
    /// the player there with whatever address.
    #[test]
    fn a_page_starts_at_its_gateway_and_baylees_own_at_the_live_one() {
        let (own, local) = (
            Some("https://play.baylee.app"),
            Some("http://127.0.0.1:28799"),
        );
        let elsewhere = "?gateway=https://gate.example";
        let live = crate::lobby::gateway_list::PINNED;
        // Its address alone tells Baylee's own page from a gateway's; a developer's
        // has to be told.
        assert!(own_page(own, false) && own_page(local, true));
        for foreign in [
            "https://play.baylee.app.example.org",
            "http://play.baylee.app",
        ] {
            assert!(!own_page(Some(foreign), false) && !own_page(Some(foreign), true));
        }
        assert!(!own_page(local, false) && !own_page(None, true));
        assert_eq!(first_gateway(own, elsewhere, true), live);
        assert_eq!(first_gateway(own, elsewhere, false), own.unwrap());
        assert_eq!(first_gateway(local, "", true), "http://127.0.0.1:28766");
        assert_eq!(first_gateway(local, "", false), local.unwrap());
        assert_eq!(
            first_gateway(local, elsewhere, true),
            "https://gate.example"
        );
        assert_eq!(first_gateway(None, "", false), "http://127.0.0.1:28766");
    }

    /// The same files at staging's address are staging's page: its gateway, its
    /// website, and nothing of live's. At live's address they are live's.
    #[test]
    fn the_page_is_the_deployments_whose_address_it_has() {
        for here in Deployment::ALL {
            let own = Some(here.play());
            assert!(own_page(own, false), "{here:?}");
            assert_eq!(website(own, ""), here.site());
            assert_eq!(website(Some(here.gateway()), ""), here.site());
            assert!(!own_page(Some(here.gateway()), false), "{here:?}");
        }
        let staging = Deployment::Staging;
        assert_eq!(
            first_gateway(Some(staging.play()), "", true),
            staging.gateway()
        );
        assert_eq!(website(Some("https://gateway.example"), ""), WEBSITE);
    }

    #[test]
    fn only_a_page_off_this_machine_is_a_developers() {
        for local in [
            "http://localhost:8080",
            "http://127.0.0.1:28766",
            "http://127.0.0.1",
            "https://localhost",
            "http://[::1]:8080",
        ] {
            assert!(served_locally(Some(local)), "{local}");
        }
        for elsewhere in [
            "https://gateway.baylee.app",
            "https://localhost.example",
            "https://127.0.0.1.example",
            "http://127.0.0.1@evil.example",
            "http://evil.example:127",
            "null",
            "",
        ] {
            assert!(!served_locally(Some(elsewhere)), "{elsewhere}");
        }
        assert!(!served_locally(None));
    }

    #[test]
    fn a_query_gives_up_its_values() {
        let query = "?a=0199-abc&b=x&c=";
        assert_eq!(query_value(query, "a").as_deref(), Some("0199-abc"));
        assert_eq!(query_value(query, "b").as_deref(), Some("x"));
        assert_eq!(query_value(query, "c"), None, "a name is no value");
        assert_eq!(query_value(query, "d"), None);
        assert_eq!(query_value("", "a"), None);
    }

    /// A link is something a stranger hands a player: on a served page it names
    /// nothing.
    #[test]
    fn a_served_page_obeys_nothing_in_its_address() {
        let query = "?gateway=https://evil.example&website=https://evil.example&token=x";
        let served = Some("https://gateway.baylee.app");
        assert_eq!(named_gateway(served, query), None);
        assert_eq!(website(served, query), WEBSITE);
        let local = Some("http://127.0.0.1:8080");
        assert_eq!(
            named_gateway(local, "?gateway=http://127.0.0.1:28766").as_deref(),
            Some("http://127.0.0.1:28766")
        );
        assert_eq!(named_gateway(local, "?gateway="), None);
        // A developer's page may go to another site of this machine only.
        assert_eq!(website(local, query), WEBSITE);
        assert_eq!(
            website(local, "?website=http://127.0.0.1:28794"),
            "http://127.0.0.1:28794"
        );
    }

    #[test]
    fn the_address_carries_the_challenge_and_never_the_verifier() {
        let mut entropy = Zeroizing::new([0; 64]);
        entropy[..32].fill(7);
        entropy[32..].fill(9);
        let sign_in = SignIn::new(&entropy);
        let address = sign_in.address("https://baylee.app/", "https://gateway.baylee.app");
        let verifier = "07".repeat(32);
        let state = "09".repeat(32);
        let challenge = hex(&Sha256::digest([7; 32]));
        assert_eq!(
            address,
            format!(
                "https://baylee.app/authorize#gateway=https://gateway.baylee.app\
                 &challenge={challenge}&state={state}"
            )
        );
        assert!(!address.contains(&verifier));
        let kept = sign_in.pending(1234.6);
        let kept: serde_json::Value = serde_json::from_str(&kept).unwrap();
        assert_eq!(kept["state"], state);
        assert_eq!(kept["verifier"], verifier);
        assert_eq!(kept["at"], 1235);
    }

    #[test]
    fn only_a_401_says_that_nobody_is_signed_in() {
        let lang = Lang::En;
        let body = br#"{"token":"t","renew_in":40,"username":null,"display_name":"Ida",
            "expires_at":1,"session_expires_at":2,"terms_stale":true}"#;
        assert_eq!(
            resumed(Some((200, body)), lang),
            Resumed::In {
                token: "t".into(),
                renew_in: 40,
                username: None,
                terms_stale: true
            }
        );
        assert_eq!(resumed(Some((401, b"")), lang), Resumed::Out);
        let elsewhere = br#"{"refusal":{"code":"continued_elsewhere"}}"#;
        assert_eq!(resumed(Some((401, elsewhere)), lang), Resumed::Elsewhere);
        let ended = br#"{"refusal":{"code":"session_ended"}}"#;
        assert_eq!(resumed(Some((401, ended)), lang), Resumed::Out);
        for later in [
            None,
            Some((503, &b""[..])),
            Some((429, b"")),
            Some((404, b"")),
            Some((200, b"<html>")),
        ] {
            assert_eq!(resumed(later, lang), Resumed::Later, "{later:?}");
        }
        assert!(matches!(
            resumed(Some((403, b"")), lang),
            Resumed::Refused(said) if !said.is_empty()
        ));
    }
}
