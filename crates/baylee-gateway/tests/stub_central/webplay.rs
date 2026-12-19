//! A browser's sign-in at the stub (`docs/proposals/browser-sign-in.md`): the
//! website's half, which hands out a code, and the three requests a gateway
//! makes.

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
}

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

    /// The website's approval: a code for session `key`, good with `verifier`.
    #[must_use]
    pub fn code(&self, key: u8, verifier: &[u8; 32]) -> String {
        let code = super::fresh_id() + &super::fresh_id();
        let challenge = Sha256::digest(verifier).into();
        let mut web = self.shared.web.lock().expect("the web");
        web.codes.insert(code.clone(), (challenge, key));
        code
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
    let key = match operation {
        "web_play_redeem" => {
            let verifier: Vec<u8> = serde_json::from_value(asked["verifier"].clone()).ok()?;
            let spent = web.codes.remove(asked["code"].as_str()?);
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
