//! Only the explicit provider selection can create an authenticated request.
//! The key is shared between model clones and kept out of the JSON envelope.
mod private_env;
#[cfg(test)]
mod tests;

use http_body_util::Full;
use hyper::{Request, Uri, body::Bytes, header::HeaderValue, service::Service};
use hyper_rustls::HttpsConnectorBuilder;
use hyper_util::service::TowerToHyperService;
use serde_json::{Value, json};
use zeroize::Zeroizing;

use crate::{DEEPSEEK_KEY_ENV, KEYCHAIN_ENV};

const ENDPOINT: &str = "https://api.deepseek.com/chat/completions";

pub(super) fn model_id(name: &str) -> Option<&str> {
    match name.strip_prefix("deepseek:")? {
        id @ ("deepseek-flash" | "deepseek-v4-pro") => Some(id),
        _ => None,
    }
}

pub(super) fn completion(
    model: &str,
    system: &str,
    prompt: &str,
    schema: &Value,
    tokens: u16,
) -> Value {
    // JSON mode guarantees the syntax only. Include the contract in the
    // system message and keep the usual typed validation at the caller.
    let instructions = format!(
        "{system}\nReturn exactly one JSON object. Example of a bilingual title value: \
         {{\"de\":\"Ein Brief\",\"en\":\"A letter\"}}. Follow this JSON schema exactly:\n{schema}"
    );
    json!({
        "model":model, "stream":false, "max_tokens":tokens,
        "thinking":{"type":"disabled"},
        "response_format":{"type":"json_object"},
        "messages":[{"role":"system","content":instructions},{"role":"user","content":prompt}],
    })
}

#[derive(Clone)]
pub(super) struct Key(HeaderValue);

impl Key {
    pub(super) fn load() -> Result<Self, &'static str> {
        if let Some(path) = std::env::var_os(crate::ADVENTURE_ENV_FILE) {
            if std::env::var_os(KEYCHAIN_ENV).is_some_and(|v| v == "1")
                || std::env::var_os(DEEPSEEK_KEY_ENV).is_some()
            {
                return Err("Select only one Adventure DeepSeek credential source");
            }
            return private_env::load(std::path::Path::new(&path));
        }
        Self::read(
            std::env::var_os(KEYCHAIN_ENV).is_some_and(|value| value == "1"),
            keychain,
            || std::env::var(DEEPSEEK_KEY_ENV).ok(),
        )
    }

    fn read(
        use_keychain: bool,
        lookup: impl FnOnce() -> Option<String>,
        environment: impl FnOnce() -> Option<String>,
    ) -> Result<Self, &'static str> {
        let key = if use_keychain {
            lookup().ok_or("DeepSeek key unavailable in the macOS Keychain")?
        } else {
            environment().ok_or("DeepSeek requires BAYLEE_ADVENTURE_DEEPSEEK_KEY")?
        };
        Self::new(key)
    }

    fn new(key: String) -> Result<Self, &'static str> {
        let key = Zeroizing::new(key);
        if !(16..=512).contains(&key.len())
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err("Invalid Adventure DeepSeek key");
        }
        // Header clones share a single allocation, wiped on its last drop.
        let bearer = Zeroizing::new(format!("Bearer {}", key.as_str()));
        let mut auth = HeaderValue::from_maybe_shared(Bytes::from_owner(bearer))
            .map_err(|_| "Invalid Adventure DeepSeek key")?;
        auth.set_sensitive(true);
        Ok(Self(auth))
    }

    fn request(&self, bytes: Vec<u8>) -> Option<Request<Full<Bytes>>> {
        let uri = Uri::from_static(ENDPOINT);
        Request::post(uri.path())
            .header("host", uri.host()?)
            .header("authorization", self.0.clone())
            .header("content-type", "application/json")
            .header("connection", "close")
            .body(Full::new(Bytes::from(bytes)))
            .ok()
    }

    pub(super) async fn post(&self, bytes: Vec<u8>, limit: usize) -> Option<Bytes> {
        #[expect(
            deprecated,
            reason = "hyper-rustls 0.27.11 deprecates the process-default provider, which with only rustls's ring feature is ring; it stays until the owner decides on aws-lc-rs"
        )]
        let https = HttpsConnectorBuilder::new()
            .with_webpki_roots()
            .https_only()
            .enable_http1()
            .build();
        let stream = TowerToHyperService::new(https)
            .call(Uri::from_static(ENDPOINT))
            .await
            .ok()?;
        super::exchange(stream, self.request(bytes)?, limit).await
    }
}

#[cfg(target_os = "macos")]
fn keychain() -> Option<String> {
    let output = std::process::Command::new("/usr/bin/security")
        .env_clear()
        .args([
            "find-generic-password",
            "-s",
            "Baylee Adventure",
            "-a",
            "DeepSeek",
            "-w",
        ])
        .output()
        .ok()?;
    let _stderr = Zeroizing::new(output.stderr);
    keychain_value(output.status.success(), output.stdout)
}

#[cfg(not(target_os = "macos"))]
fn keychain() -> Option<String> {
    None
}

#[cfg(any(test, target_os = "macos"))]
fn keychain_value(success: bool, stdout: Vec<u8>) -> Option<String> {
    let data = Zeroizing::new(stdout);
    if !success {
        return None;
    }
    let key = std::str::from_utf8(&data).ok()?;
    Some(key.strip_suffix('\n').unwrap_or(key).to_owned())
}
