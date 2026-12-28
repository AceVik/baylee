//! What a page asks of the account worker, in the spike's few words.
use baylee_account::{Account, Endpoint, chat_api, social as api};
use wasm_bindgen::prelude::*;

fn js<T, E: std::fmt::Debug>(said: Result<T, E>) -> Result<T, JsError> {
    said.map_err(|why| JsError::new(&format!("{why:?}")))
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}

/// Central's own origin (its documents are bound to it) and the address of
/// the listener that answers a page.
#[wasm_bindgen]
pub fn route(from: String, to: String) {
    let _ = baylee_account::ROUTE.set((from, to));
}

#[wasm_bindgen]
pub struct Signed(Account);

#[wasm_bindgen]
impl Signed {
    /// The desktop's own sign-in, whole: discovery, the password's proof, the
    /// account document read and opened, the restore confirmed, the terms.
    #[wasm_bindgen(constructor)]
    pub fn login(endpoint: &str, name: String, password: String) -> Result<Signed, JsError> {
        let endpoint = js(Endpoint::development(endpoint))?;
        js(Account::login(endpoint, name, password, Vec::new())).map(Self)
    }

    /// The opened account document.
    pub fn document(&self) -> String {
        let data = self.0.data();
        serde_json::json!({"gateways": data.gateways, "preferences": data.preferences}).to_string()
    }

    pub fn save(&mut self, preferences: &str) -> Result<(), JsError> {
        let preferences = js(serde_json::from_str(preferences))?;
        js(self.0.save(Some(preferences), None))
    }

    pub fn accept_terms(&mut self) -> Result<(), JsError> {
        use baylee_account::terms::TermsSubject;
        match js(self.0.central_terms())? {
            Some(terms) => js(self.0.accept_terms(TermsSubject::Central, &terms.version)).map(drop),
            None => Ok(()),
        }
    }

    pub fn decks(&mut self) -> Result<usize, JsError> {
        js(self.0.list_decks()).map(|rows| rows.len())
    }

    pub fn contacts(&self) -> Result<usize, JsError> {
        match js(self.0.social(api::SocialRequest::Contacts))? {
            api::SocialResponse::Contacts { contacts } => Ok(contacts.len()),
            _ => Err(JsError::new("another answer")),
        }
    }

    pub fn chat_device(&self) -> Result<(), JsError> {
        let _ = std::mem::size_of::<chat_api::ChatRequest>();
        js(self.0.chat_identity()).map(drop)
    }

    pub fn renew(&mut self) -> Result<(), JsError> {
        js(self.0.renew()).map(drop)
    }

    /// Without `Bearer `, for the push socket.
    pub fn token(&self) -> Option<String> {
        let header = self.0.bearer_header()?;
        header.strip_prefix("Bearer ").map(str::to_owned)
    }

    pub fn clock_offset(&self) -> Option<f64> {
        self.0.clock_offset().map(|ms| ms as f64)
    }

    pub fn logout(self) -> Result<(), JsError> {
        js(self.0.logout())
    }
}

// What `std` does on this target when the desktop's code is run as it is.
#[wasm_bindgen]
pub fn std_instant() {
    std::hint::black_box(std::time::Instant::now());
}
#[wasm_bindgen]
pub fn std_system_time() {
    std::hint::black_box(std::time::SystemTime::now());
}
#[wasm_bindgen]
pub fn std_sleep() {
    std::thread::sleep(std::time::Duration::from_millis(1));
}
#[wasm_bindgen]
pub fn std_thread() -> bool {
    std::thread::Builder::new().spawn(|| ()).is_ok()
}
#[wasm_bindgen]
pub fn std_recv_timeout() {
    let (_send, receive) = std::sync::mpsc::sync_channel::<()>(1);
    let _ = receive.recv_timeout(std::time::Duration::from_millis(1));
}

/// The way a browser is meant to sign in: a one-time claim with a key of its
/// own, approved on the website, which seals the master key to it. No
/// password and no Argon2 on this side.
#[wasm_bindgen]
pub struct Claim(baylee_account::PairingClaim);

#[wasm_bindgen]
impl Claim {
    #[wasm_bindgen(constructor)]
    pub fn new(endpoint: &str, handle: &[u8], secret: &[u8]) -> Result<Claim, JsError> {
        let endpoint = js(Endpoint::development(endpoint))?;
        js(Account::claim_pairing(
            endpoint,
            js(handle.try_into())?,
            js(secret.try_into())?,
        ))
        .map(Self)
    }
    pub fn code(&self) -> String {
        self.0.comparison_code()
    }
    pub fn approved(&self) -> Result<bool, JsError> {
        js(self.0.approved())
    }
    pub fn redeem(self) -> Result<Signed, JsError> {
        js(js(self.0.redeem())?.accept()).map(Signed)
    }
}
