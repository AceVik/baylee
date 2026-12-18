//! One blocking API call on a seat worker. The caller supplies only this
//! chair's prompt. Never send provider diagnostics or headers to the lobby.

use baylee_client_core::llmseat::{keys::key_fault, shaped_like_a_key};
use bevy::log::tracing::dispatcher::{self, Dispatch};
use std::{sync::LazyLock, time::Duration};
use ureq::http::HeaderValue;
use url::Url;
use zeroize::Zeroizing;

mod catalog;
#[cfg(test)]
mod tests;
mod wire;

pub(crate) use catalog::{efforts, models};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) enum Adapter {
    OpenAi,
    Anthropic,
    Gemini,
    Bedrock,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Error {
    Configuration,
    Authentication,
    Quota,
    Network,
    Rejected,
    InvalidReply,
}

// This is also the vault's parser. Never let a model edit change the
// authority or the path prefix a saved token was approved for.
pub(crate) fn endpoint(adapter: Adapter, base: &str, model: &str) -> Result<Url, Error> {
    if base.len() > 2048
        || !base.starts_with("https://")
        || base.starts_with("https:///")
        || base.contains(['@', '?', '#', '\\', '%'])
        || !base.bytes().all(|b| b.is_ascii_graphic())
        || base.split('/').any(|part| matches!(part, "." | ".."))
        || model.is_empty()
        || model.len() > 200
        || !model.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(b, b'.' | b'-' | b'_')
                || (adapter != Adapter::Gemini && b == b':')
                || (matches!(adapter, Adapter::Anthropic | Adapter::OpenAi) && b == b'/')
        })
        || matches!(model, "." | "..")
        || [base, model].iter().any(|value| {
            shaped_like_a_key(value) || value.contains("AIza") || value.contains("ABSK")
        })
    {
        return Err(Error::Configuration);
    }
    let mut url = Url::parse(base).map_err(|_| Error::Configuration)?;
    if !url.has_host() || url.port() == Some(0) {
        return Err(Error::Configuration);
    }
    let path = url.path().trim_end_matches('/');
    let path = match adapter {
        Adapter::OpenAi if path.ends_with("/chat/completions") => path.to_owned(),
        Adapter::OpenAi if path.is_empty() && url.host_str() == Some("api.openai.com") => {
            "/v1/chat/completions".to_owned()
        }
        Adapter::OpenAi => format!("{path}/chat/completions"),
        Adapter::Anthropic if path.ends_with("/messages") => path.to_owned(),
        Adapter::Anthropic if path.ends_with("/v1") => format!("{path}/messages"),
        Adapter::Anthropic => format!("{path}/v1/messages"),
        Adapter::Bedrock => format!("{path}/model/{model}/converse"),
        Adapter::Gemini => {
            let path = if path.is_empty() { "/v1beta" } else { path };
            format!("{path}/models/{model}:generateContent")
        }
    };
    url.set_path(&path);
    Ok(url)
}

fn settings() -> ureq::config::ConfigBuilder<ureq::typestate::AgentScope> {
    ureq::Agent::config_builder()
        .tls_config(crate::transport::tls(false))
        .https_only(true)
        .http_status_as_error(false)
        .max_redirects(0)
        .proxy(None)
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_global(Some(Duration::from_secs(25)))
}

pub(crate) fn ask(
    adapter: Adapter,
    base: &str,
    model: &str,
    key: &str,
    system: &str,
    prompt: &str,
    effort: Option<&str>,
) -> Result<String, Error> {
    static HTTP: LazyLock<ureq::Agent> = LazyLock::new(|| settings().build().new_agent());
    let url = endpoint(adapter, base, model)?;
    let choices = efforts(adapter, base, model);
    if effort.is_some_and(|level| !choices.contains(&level)) {
        return Err(Error::Configuration);
    }
    let effort = effort.or_else(|| choices.first().copied());
    post(
        &HTTP,
        adapter,
        &url,
        key,
        &wire::body(adapter, &url, model, system, prompt, effort),
    )
}

fn post(
    http: &ureq::Agent,
    adapter: Adapter,
    url: &Url,
    key: &str,
    body: &[u8],
) -> Result<String, Error> {
    // Match the native transport: keep trace-level wire data out of Bevy logs.
    let _private = dispatcher::set_default(&Dispatch::none());
    if key_fault(key).is_some() || !key.is_ascii() || body.len() > 1024 * 1024 {
        return Err(Error::Configuration);
    }
    let mut request = http
        .post(url.as_str())
        .header("content-type", "application/json");
    let (name, value) = match adapter {
        Adapter::OpenAi | Adapter::Bedrock => {
            ("authorization", Zeroizing::new(format!("Bearer {key}")))
        }
        Adapter::Anthropic => {
            request = request.header("anthropic-version", "2023-06-01");
            ("x-api-key", Zeroizing::new(key.to_owned()))
        }
        Adapter::Gemini => ("x-goog-api-key", Zeroizing::new(key.to_owned())),
    };
    let mut token = HeaderValue::from_bytes(value.as_bytes()).map_err(|_| Error::Configuration)?;
    token.set_sensitive(true);
    let mut response = request
        .header(name, token)
        .send(body)
        .map_err(|_| Error::Network)?;
    match response.status().as_u16() {
        200 => {}
        401 | 403 => return Err(Error::Authentication),
        402 | 429 => return Err(Error::Quota),
        408 | 500..=599 => return Err(Error::Network),
        _ => return Err(Error::Rejected),
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(512 * 1024)
        .read_to_vec()
        .map_err(|_| Error::InvalidReply)?;
    let text = wire::reply(adapter, &bytes)?;
    if text.contains(key) {
        return Err(Error::InvalidReply);
    }
    Ok(text)
}
