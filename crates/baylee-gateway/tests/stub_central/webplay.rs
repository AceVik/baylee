//! A browser's sign-in at the stub
//! (`docs/history/2026-12-30-proposals/browser-sign-in.md`): the website's
//! half, which hands out a code, and the three requests a gateway makes.

use super::{Answer, Shared, Stub, sid_of};
use sha2::{Digest as _, Sha256};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

/// How long a request of these takes once [`Stub::web_play_hangs`]: longer
/// than a gateway takes to start and let somebody in.
pub const HANGS: Duration = Duration::from_secs(25);

/// What the stub holds of it.
#[derive(Default)]
pub struct Web {
    /// A Central that does not know these requests refuses them.
    serves: bool,
    /// It answers these [`HANGS`] late.
    hangs: bool,
    /// How many of these it was asked.
    asked: u64,
    /// Each open code with its challenge and the session it is for.
    codes: HashMap<String, ([u8; 32], u8)>,
    /// The play sessions that stand, by `sid`.
    open: HashMap<String, u8>,
    /// Every `sid` a gateway ended.
    ended: HashSet<String>,
    /// The running second and the codes taken in it, as Central counts them.
    second: Option<(Instant, u32)>,
    /// How many codes came to a second that was full.
    busy: u64,
}

/// How many codes Central takes from one gateway in a second
/// (`central-identity`'s `PLAY_REDEEMS`).
const CODES_A_SECOND: u32 = 16;

impl Stub {
    /// From now on it serves a browser's sign-in, or no longer.
    pub fn serves_web_play(&self, serves: bool) {
        self.shared.web.lock().expect("the web").serves = serves;
    }

    /// From now on these requests wait for their answer.
    pub fn web_play_hangs(&self) {
        self.shared.web.lock().expect("the web").hangs = true;
    }

    /// Waits until more than `seen` of these requests were answered.
    pub fn web_play_asked_after(&self, seen: u64) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.shared.web.lock().expect("the web").asked <= seen {
            assert!(Instant::now() < deadline, "the gateway never asked");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// How many of these requests came, and how many of them were a code too
    /// many for their second.
    pub fn web_play_asked(&self) -> (u64, u64) {
        let web = self.shared.web.lock().expect("the web");
        (web.asked, web.busy)
    }

    /// The website's approval: a code for session `key`, good with `verifier`.
    #[must_use]
    pub fn code(&self, key: u8, verifier: &[u8; 32]) -> String {
        self.shared.approve(key, Sha256::digest(verifier).into())
    }

    /// The gateway's page is served at `origin`, by a server in front of it.
    pub fn gateway_is_at(&self, origin: &str) {
        origin.clone_into(&mut self.shared.gateway.lock().expect("the name"));
    }

    /// Whether a gateway ended session `key`.
    #[must_use]
    pub fn web_ended(&self, key: u8) -> bool {
        let web = self.shared.web.lock().expect("the web");
        web.ended.contains(&sid_of(key))
    }

    /// The gateway is on another port since it restarted.
    pub fn gateway_moved(&self, port: u16) {
        *self.shared.gateway.lock().expect("the name") = super::origin_of(port);
    }

    /// Session `key` is over at Central: no refresh finds it.
    pub fn web_over(&self, key: u8) {
        self.shared
            .web
            .lock()
            .expect("the web")
            .open
            .remove(&sid_of(key));
    }
}

impl Shared {
    fn approve(&self, key: u8, challenge: [u8; 32]) -> String {
        let code = super::fresh_id() + &super::fresh_id();
        let mut web = self.web.lock().expect("the web");
        web.codes.insert(code.clone(), (challenge, key));
        code
    }
}

/// baylee.app's page for a browser with no Central behind it: it asks nothing
/// and sends the player back. For a run by hand
/// (`e2e_browser_sign_in::a_central_for_a_browser_by_hand`).
const AUTHORIZE: &str = r#"<!doctype html><title>Stand-in for baylee.app</title>
<h1>Stand-in for baylee.app</h1><button>Continue as the test player</button><script>
const asked = new URLSearchParams(location.hash.slice(1));
history.replaceState(null, "", location.pathname);
document.querySelector("button").onclick = async () => {
  const said = await fetch("/approve", { method: "POST", body: asked.get("challenge") });
  location.assign(`${asked.get("gateway")}/play/#code=${await said.text()}&state=${asked.get("state")}`);
};
</script>"#;

/// What the stand-in for the website answers; `None` for any other request.
pub(super) fn website(line: &str, body: &[u8], shared: &Shared) -> Option<Answer> {
    if line.starts_with("GET /authorize ") {
        return Some(("200 OK", "text/html", AUTHORIZE.into()));
    }
    let challenge = line.starts_with("POST /approve ").then(|| {
        let digit = |byte: u8| char::from(byte).to_digit(16).map(|d| d as u8);
        body.as_chunks::<2>()
            .0
            .iter()
            .map(|pair| Some(digit(pair[0])? << 4 | digit(pair[1])?))
            .collect::<Option<Vec<u8>>>()
    })??;
    let code = shared.approve(1, challenge.try_into().ok()?);
    Some(("200 OK", "text/plain", code.into_bytes()))
}

/// What a request of these three is answered; `None` for any other.
pub(super) fn reply(shared: &Shared, body: &[u8]) -> Option<Answer> {
    const REFUSED: Answer = ("401 Unauthorized", "text/plain", Vec::new());
    let asked: serde_json::Value = serde_json::from_slice(body).ok()?;
    let operation = asked["operation"].as_str()?;
    if !operation.starts_with("web_play_") {
        return None;
    }
    if shared.web.lock().expect("the web").hangs {
        std::thread::sleep(HANGS);
    }
    let mut web = shared.web.lock().expect("the web");
    web.asked += 1;
    if !web.serves {
        return Some(REFUSED);
    }
    if operation == "web_play_redeem" {
        let (began, taken) = web
            .second
            .filter(|(began, _)| began.elapsed() < Duration::from_secs(1))
            .unwrap_or((Instant::now(), 0));
        if taken == CODES_A_SECOND {
            web.busy += 1;
            return Some(("429 Too Many Requests", "text/plain", Vec::new()));
        }
        web.second = Some((began, taken + 1));
    }
    let key = match operation {
        "web_play_redeem" => {
            let verifier: Vec<u8> = serde_json::from_value(asked["verifier"].clone()).ok()?;
            // Bytes on Central's wire, hex on the page's.
            let code: baylee_account::Token = serde_json::from_value(asked["code"].clone()).ok()?;
            let spent = web.codes.remove(code.hex().as_str());
            spent
                .filter(|(challenge, _)| Sha256::digest(&verifier)[..] == challenge[..])
                .map(|(_, key)| key)
        }
        "web_play_refresh" => web.open.get(asked["sid"].as_str()?).copied(),
        "web_play_end" => {
            let sid = asked["sid"].as_str()?.to_owned();
            web.open.remove(&sid);
            web.ended.insert(sid);
            let done = br#"{"result":"done"}"#.to_vec();
            return Some(("200 OK", "application/json", done));
        }
        _ => None,
    };
    let Some(key) = key else {
        return Some(REFUSED);
    };
    web.open.insert(sid_of(key), key);
    let audience = shared.gateway.lock().expect("the name").clone();
    let claims = shared.claims(audience, key);
    let body = serde_json::json!({
        "result": "web_play_session",
        "token": shared.key.sign(&claims).expect("signed").as_str(),
        "expires_at": claims.exp,
        "ends_at": claims.iat + 12 * 3600,
    });
    Some(("200 OK", "application/json", body.to_string().into_bytes()))
}
