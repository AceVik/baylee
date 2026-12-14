//! Structured writing for the Adventure coordinator and editor. One bounded
//! request to a fixed numeric loopback socket. No proxies, redirects, model
//! management, tools, retry loops or content logging.
#![forbid(unsafe_code)]
#[cfg(test)]
mod tests;

use http_body_util::{BodyExt, Full, Limited};
use hyper::{Request, StatusCode, body::Bytes, client::conn::http1};
use hyper_util::rt::TokioIo;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{net::Ipv4Addr, time::Duration};
use tokio::{net::TcpStream, time::timeout};

#[derive(Clone, Copy)]
enum Service {
    Ollama,
    Studio,
}

/// An operator-selected local model. Callers must validate the returned
/// object against their own typed contract and semantic rules.
#[derive(Clone)]
pub struct Model {
    name: String,
    service: Service,
    port: u16,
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
    /// Accept a short model alias with an optional tag. LM Studio can also
    /// address an installed model by publisher and model ID after unloading.
    pub fn local(name: String) -> Option<Self> {
        let (service, port, name) = if let Some(alias) = name.strip_prefix("lmstudio:") {
            (Service::Studio, 1234, alias.to_owned())
        } else {
            (Service::Ollama, 11434, name)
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
                matches!(service, Service::Studio) && valid(publisher) && valid(model)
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
        Some(Self {
            name,
            service,
            port,
        })
    }

    /// The small budget for a three-step personal epilogue.
    pub async fn plan(&self, system: &str, prompt: &str, schema: Value) -> Option<String> {
        // LM Studio counts reasoning tokens against max_tokens. Keep the
        // same hard limit on the actual story, including for thinking models.
        let (seconds, tokens) = match self.service {
            Service::Ollama => (20, 1280),
            Service::Studio => (90, 3072),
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
        if system.len().saturating_add(prompt.len()) > limits.envelope || !schema.is_object() {
            return None;
        }
        let body = match self.service {
            Service::Ollama => json!({
                "model":self.name, "stream":false,"think":false,
                "format":schema, "system":system,"prompt":prompt,
                "options":{"temperature":0.4,"num_predict":limits.tokens,
                    "num_ctx":if limits.tokens>2048 {16_384}else{4096}}
            }),
            Service::Studio => json!({
                "model":self.name,"stream":false,"max_tokens":limits.tokens,"temperature":0.4,
                "ttl":900,
                "messages":[{"role":"system","content":system},{"role":"user","content":prompt}],
                "response_format":{"type":"json_schema","json_schema":{
                    "name":"adventure","strict":true,"schema":schema
                }}
            }),
        };
        let bytes = serde_json::to_vec(&body).ok()?;
        if bytes.len() > limits.envelope {
            return None;
        }
        let response = timeout(
            Duration::from_secs(limits.seconds),
            self.post(bytes, limits.envelope),
        )
        .await
        .ok()??;
        let text = match self.service {
            Service::Ollama => {
                let result: Generated = serde_json::from_slice(&response).ok()?;
                result.done.then_some(result.response)?
            }
            Service::Studio => {
                let Completion { choices: [choice] } = serde_json::from_slice(&response).ok()?;
                if choice
                    .finish_reason
                    .as_deref()
                    .is_some_and(|stop| stop != "stop")
                {
                    return None;
                }
                choice.message.content
            }
        };
        if text.len() > limits.output || !serde_json::from_str::<Value>(&text).ok()?.is_object() {
            return None;
        }
        Some(text)
    }

    async fn post(&self, bytes: Vec<u8>, limit: usize) -> Option<Bytes> {
        let path = match self.service {
            Service::Ollama => "/api/generate",
            Service::Studio => "/v1/chat/completions",
        };
        let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, self.port))
            .await
            .ok()?;
        let request = Request::post(path)
            .header("host", format!("127.0.0.1:{}", self.port))
            .header("content-type", "application/json")
            .header("connection", "close")
            .body(Full::new(Bytes::from(bytes)))
            .ok()?;
        let (mut sender, connection) = http1::Builder::new()
            .max_buf_size(16 * 1024)
            .handshake(TokioIo::new(stream))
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
        // Dropping on deadline or shutdown closes the socket and aborts
        // both futures. No detached executor task outlives the limiter.
        let (reply, _) = tokio::join!(receive, connection);
        reply
    }
}
