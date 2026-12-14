//! Structured writing for the Adventure coordinator and editor. One bounded
//! request to loopback or an explicitly selected HTTPS service. No proxies,
//! redirects, model management, tools, retry loops or content logging.
#![forbid(unsafe_code)]
mod deepseek;
#[cfg(test)]
mod tests;

use http_body_util::{BodyExt, Full, Limited};
use hyper::{Request, StatusCode, body::Bytes, client::conn::http1};
use hyper_util::rt::TokioIo;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{net::Ipv4Addr, time::Duration};
use tokio::{net::TcpStream, time::timeout};

/// The operator's key is consulted only for an explicitly selected `DeepSeek` model.
pub const DEEPSEEK_KEY_ENV: &str = "BAYLEE_ADVENTURE_DEEPSEEK_KEY";

/// Absolute path of the owner's private Adventure environment file.
pub const ADVENTURE_ENV_FILE: &str = "BAYLEE_ADVENTURE_ENV_FILE";

/// Setting this to `1` selects the macOS Keychain instead of the environment key.
pub const KEYCHAIN_ENV: &str = "BAYLEE_ADVENTURE_KEYCHAIN";

#[derive(Clone)]
enum Service {
    Ollama(u16),
    Studio(u16),
    DeepSeek(deepseek::Key),
}

/// An operator-selected model. Callers must validate the returned
/// object against their own typed contract and semantic rules.
#[derive(Clone)]
pub struct Model {
    name: String,
    service: Service,
}

#[derive(Clone, Copy)]
struct Limits {
    envelope: usize,
    output: usize,
    tokens: u16,
    seconds: u64,
}

#[derive(Deserialize)]
struct Generated {
    done: bool,
    response: String,
}

#[derive(Deserialize)]
struct Completion {
    choices: [Choice; 1],
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct Message {
    content: String,
}

impl Model {
    /// Recognize a supported remote selection without looking up credentials.
    pub fn is_deepseek(name: &str) -> bool {
        deepseek::model_id(name).is_some()
    }

    /// Whether a request with this configuration will leave the machine.
    pub fn is_remote(&self) -> bool {
        matches!(self.service, Service::DeepSeek(_))
    }

    /// Resolve an operator-selected model. Performs no network operations.
    ///
    /// # Errors
    /// Rejects invalid selections and missing or malformed remote credentials.
    pub fn configured(name: String) -> Result<Self, &'static str> {
        Self::configure(name, deepseek::Key::load)
    }

    fn configure(
        name: String,
        key: impl FnOnce() -> Result<deepseek::Key, &'static str>,
    ) -> Result<Self, &'static str> {
        if let Some(id) = deepseek::model_id(&name) {
            return Ok(Self {
                name: id.to_owned(),
                service: Service::DeepSeek(key()?),
            });
        }
        Self::local(name).ok_or("Unknown or invalid Adventure model selection")
    }

    /// Accept a short model alias with an optional tag. LM Studio can also
    /// address an installed model by publisher and model ID after unloading.
    pub fn local(name: String) -> Option<Self> {
        // Never reinterpret a remote selection (even a typo in the model ID)
        // as a local Ollama model and tag.
        if name
            .split_once(':')
            .is_some_and(|(prefix, _)| prefix.eq_ignore_ascii_case("deepseek"))
        {
            return None;
        }
        let (service, name) = if let Some(alias) = name.strip_prefix("lmstudio:") {
            (Service::Studio(1234), alias.to_owned())
        } else {
            (Service::Ollama(11434), name)
        };
        let valid = |part: &str| {
            part.as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphanumeric)
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
        };
        let valid_id = match name.split_once('/') {
            Some((publisher, model)) => {
                matches!(service, Service::Studio(_)) && valid(publisher) && valid(model)
            }
            None => name.split(':').count() <= 2 && name.split(':').all(valid),
        };
        if name.len() > 96
            || name.contains("..")
            || name.to_ascii_lowercase().contains("cloud")
            || !valid_id
        {
            return None;
        }
        Some(Self { name, service })
    }

    /// The small budget for a three-step personal epilogue.
    pub async fn plan(&self, system: &str, prompt: &str, schema: Value) -> Option<String> {
        // LM Studio counts reasoning tokens against max_tokens. Keep the
        // same hard limit on the actual story, including for thinking models.
        let (seconds, tokens) = match self.service {
            Service::Ollama(_) | Service::DeepSeek(_) => (20, 1280),
            Service::Studio(_) => (90, 3072),
        };
        self.generate(
            system,
            prompt,
            schema,
            Limits {
                envelope: 32 * 1024,
                output: 8192,
                tokens,
                seconds,
            },
        )
        .await
    }

    /// The larger, operator-initiated editor proposal budget.
    pub async fn propose(&self, system: &str, prompt: &str, schema: Value) -> Option<String> {
        self.generate(
            system,
            prompt,
            schema,
            Limits {
                envelope: 128 * 1024,
                output: 64 * 1024,
                tokens: 4096,
                seconds: 120,
            },
        )
        .await
    }

    async fn generate(
        &self,
        system: &str,
        prompt: &str,
        schema: Value,
        limits: Limits,
    ) -> Option<String> {
        let bytes = self.body(system, prompt, &schema, limits)?;
        let response = timeout(
            Duration::from_secs(limits.seconds),
            self.post(bytes, limits.envelope),
        )
        .await
        .ok()??;
        self.decode(&response, limits.output)
    }

    fn body(&self, system: &str, prompt: &str, schema: &Value, limits: Limits) -> Option<Vec<u8>> {
        if system.len().saturating_add(prompt.len()) > limits.envelope || !schema.is_object() {
            return None;
        }
        let body = match self.service {
            Service::Ollama(_) => json!({
                "model":self.name, "stream":false,"think":false,
                "format":schema, "system":system,"prompt":prompt,
                "options":{"temperature":0.4,"num_predict":limits.tokens,
                    "num_ctx":if limits.tokens>2048 {16_384}else{4096}}
            }),
            Service::Studio(_) => json!({
                "model":self.name,"stream":false,"max_tokens":limits.tokens,"temperature":0.4,
                "ttl":900,
                "messages":[{"role":"system","content":system},{"role":"user","content":prompt}],
                "response_format":{"type":"json_schema","json_schema":{
                    "name":"adventure","strict":true,"schema":schema
                }}
            }),
            Service::DeepSeek(_) => {
                deepseek::completion(&self.name, system, prompt, schema, limits.tokens)
            }
        };
        let bytes = serde_json::to_vec(&body).ok()?;
        (bytes.len() <= limits.envelope).then_some(bytes)
    }

    fn decode(&self, response: &[u8], output: usize) -> Option<String> {
        let text = match self.service {
            Service::Ollama(_) => {
                let result: Generated = serde_json::from_slice(response).ok()?;
                result.done.then_some(result.response)?
            }
            Service::Studio(_) | Service::DeepSeek(_) => {
                let Completion { choices: [choice] } = serde_json::from_slice(response).ok()?;
                match choice.finish_reason.as_deref() {
                    Some("stop") => {}
                    None if !self.is_remote() => {}
                    _ => return None,
                }
                choice.message.content
            }
        };
        if text.len() > output || !serde_json::from_str::<Value>(&text).ok()?.is_object() {
            return None;
        }
        Some(text)
    }

    async fn post(&self, bytes: Vec<u8>, limit: usize) -> Option<Bytes> {
        let (path, port) = match &self.service {
            Service::Ollama(port) => ("/api/generate", *port),
            Service::Studio(port) => ("/v1/chat/completions", *port),
            Service::DeepSeek(key) => return key.post(bytes, limit).await,
        };
        let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await.ok()?;
        let request = Request::post(path)
            .header("host", format!("127.0.0.1:{port}"))
            .header("content-type", "application/json")
            .header("connection", "close")
            .body(Full::new(Bytes::from(bytes)))
            .ok()?;
        exchange(TokioIo::new(stream), request, limit).await
    }
}

// A single connection without a proxy, redirects, retries or detached work.
// Dropping the outer deadline cancels the handshake and both HTTP futures.
async fn exchange(
    stream: impl hyper::rt::Read + hyper::rt::Write + Unpin,
    request: Request<Full<Bytes>>,
    limit: usize,
) -> Option<Bytes> {
    let (mut sender, connection) = http1::Builder::new()
        .max_buf_size(16 * 1024)
        .handshake(stream)
        .await
        .ok()?;
    let receive = async move {
        let response = sender.send_request(request).await.ok()?;
        if response.status() != StatusCode::OK {
            return None;
        }
        Some(
            Limited::new(response.into_body(), limit)
                .collect()
                .await
                .ok()?
                .to_bytes(),
        )
    };
    let (reply, _) = tokio::join!(receive, connection);
    reply
}
