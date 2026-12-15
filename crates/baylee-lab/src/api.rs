//! The gateway's routes this tool uses, with a timeout on every request and
//! the error body kept when the gateway refuses.

use crate::session::Session;
use anyhow::{Context as _, Result, anyhow, bail};
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;

/// Longest answer read.
const LIMIT: u64 = 1 << 20;

/// A gateway and the session that speaks to it.
pub struct Gateway {
    agent: ureq::Agent,
    base: String,
    session: std::sync::Mutex<Session>,
    /// A fresh session when the gateway says the one held has lapsed (`401`).
    renew: Option<Renew>,
}

/// How a lapsed session is replaced.
type Renew = Box<dyn Fn() -> Result<Session> + Send + Sync>;

/// What an answer said: its status and body.
pub struct Reply {
    /// The HTTP status.
    pub status: u16,
    /// The body as text, trimmed for display.
    pub body: String,
}

impl Reply {
    /// Whether the status is a success.
    #[must_use]
    pub const fn ok(&self) -> bool {
        self.status >= 200 && self.status < 300
    }

    /// The body parsed as `T`.
    ///
    /// # Errors
    /// When it is no `T`, or the status was not a success (the body, which
    /// the gateway wrote for people, is in the message).
    pub fn json<T: for<'de> Deserialize<'de>>(&self) -> Result<T> {
        if !self.ok() {
            bail!("the gateway answered {}: {}", self.status, self.body);
        }
        serde_json::from_str(&self.body)
            .with_context(|| format!("an unexpected answer: {}", self.body))
    }

    /// The error text a refusal carries, for a message.
    #[must_use]
    pub fn describe(&self) -> String {
        format!("{}: {}", self.status, self.body)
    }
}

impl Gateway {
    /// A client for `base` (`https`, or `http` to loopback).
    #[must_use]
    pub fn new(base: &str, session: Session) -> Self {
        let agent = ureq::Agent::config_builder()
            .https_only(base.starts_with("https://"))
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(30)))
            .timeout_connect(Some(Duration::from_secs(5)))
            .build()
            .new_agent();
        Self {
            agent,
            base: base.to_owned(),
            session: std::sync::Mutex::new(session),
            renew: None,
        }
    }

    /// This client, replacing its session with `renew` once whenever the
    /// gateway answers `401`.
    #[must_use]
    pub fn renewing(mut self, renew: impl Fn() -> Result<Session> + Send + Sync + 'static) -> Self {
        self.renew = Some(Box::new(renew));
        self
    }

    fn header(&self) -> String {
        self.session
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .header()
    }

    /// `call` with the session's header, and once more with a renewed one
    /// after a `401`.
    fn authorized(&self, call: impl Fn(&str) -> Result<Reply>) -> Result<Reply> {
        let reply = call(&self.header())?;
        let Some(renew) = self.renew.as_ref().filter(|_| reply.status == 401) else {
            return Ok(reply);
        };
        let fresh = renew()?;
        *self
            .session
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = fresh;
        call(&self.header())
    }

    /// The base address, for a pilot's `{gateway}`.
    #[must_use]
    pub fn base(&self) -> &str {
        &self.base
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    fn reply(mut response: ureq::http::Response<ureq::Body>) -> Result<Reply> {
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .with_config()
            .limit(LIMIT)
            .read_to_string()
            .context("reading the answer")?;
        Ok(Reply {
            status,
            body: body.trim().to_owned(),
        })
    }

    /// `GET path`.
    ///
    /// # Errors
    /// When the gateway cannot be reached (a refusal is a [`Reply`]).
    pub fn get(&self, path: &str) -> Result<Reply> {
        self.authorized(|auth| {
            let response = self
                .agent
                .get(self.url(path))
                .header("Authorization", auth)
                .call()
                .map_err(|e| anyhow!("GET {path}: {e}"))?;
            Self::reply(response)
        })
    }

    /// `POST path` with no body.
    ///
    /// # Errors
    /// As [`Gateway::get`].
    pub fn post_empty(&self, path: &str) -> Result<Reply> {
        self.authorized(|auth| {
            let response = self
                .agent
                .post(self.url(path))
                .header("Authorization", auth)
                .send_empty()
                .map_err(|e| anyhow!("POST {path}: {e}"))?;
            Self::reply(response)
        })
    }

    /// `POST path` with a JSON body.
    ///
    /// # Errors
    /// As [`Gateway::get`].
    pub fn post_json(&self, path: &str, body: &Value) -> Result<Reply> {
        self.authorized(|auth| {
            let response = self
                .agent
                .post(self.url(path))
                .header("Authorization", auth)
                .content_type("application/json")
                .send(body.to_string().as_bytes())
                .map_err(|e| anyhow!("POST {path}: {e}"))?;
            Self::reply(response)
        })
    }
}

/// `POST /lab/tables`' answer.
#[derive(Debug, Deserialize)]
pub struct Opened {
    /// The table's game id.
    pub game_id: String,
    /// The chairs open for seat bridges.
    pub chairs: Vec<usize>,
}

/// `POST …/ticket`'s answer.
#[derive(Deserialize)]
pub struct Ticket {
    /// The single-use ticket. Never printed.
    pub ticket: String,
}

/// `GET /lab/tables/{id}`'s answer.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Status {
    /// `waiting`, `playing`, `over` or `gone`.
    pub state: String,
    /// The winning chairs once over.
    #[serde(default)]
    pub winners: Option<Vec<u32>>,
    /// The turn it ended on.
    #[serde(default)]
    pub turn: Option<u32>,
    /// Why it ended.
    #[serde(default)]
    pub reason: Option<String>,
    /// The seed, a decimal string, once told.
    #[serde(default)]
    pub seed: Option<String>,
}

impl Status {
    /// Whether the table will change no more.
    #[must_use]
    pub fn finished(&self) -> bool {
        matches!(self.state.as_str(), "over" | "gone")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_keeps_its_body() {
        let reply = Reply {
            status: 409,
            body: "not everyone is ready".into(),
        };
        let err = reply.json::<Opened>().unwrap_err().to_string();
        assert!(err.contains("409") && err.contains("not everyone is ready"));
    }

    #[test]
    fn a_status_parses_with_missing_fields() {
        let reply = Reply {
            status: 200,
            body: r#"{"state":"over","tag":"t","winners":[1],"turn":9,"reason":"x","seed":"42"}"#
                .into(),
        };
        let status: Status = reply.json().unwrap();
        assert!(status.finished());
        assert_eq!(status.winners, Some(vec![1]));
        let waiting: Status = Reply {
            status: 200,
            body: r#"{"state":"waiting","tag":""}"#.into(),
        }
        .json()
        .unwrap();
        assert!(!waiting.finished() && waiting.seed.is_none());
    }
}
