//! What a client's own output says about its plan and its sign-in: the only
//! way it tells why it stopped. Every line is data; nothing here acts on
//! anything but the few words below.

use serde_json::Value;

/// From this share of its plan's quota on, a run ends: past the quota a
/// client may go on with bought credits, which nobody allowed here.
pub(crate) const FULL: f64 = 95.0;

/// Why a client cannot go on with any game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cause {
    /// Its plan's quota is used up, or nearly.
    Quota,
    /// Its sign-in was refused.
    SignIn,
}

impl Cause {
    /// Its word on the controller's pipes.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Quota => "quota",
            Self::SignIn => "sign_in",
        }
    }

    pub(crate) fn from_word(word: &str) -> Option<Self> {
        [Self::Quota, Self::SignIn]
            .into_iter()
            .find(|cause| cause.as_str() == word)
    }
}

/// What one line said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Signal {
    /// The share of the plan's quota used, in percent, and when it is full
    /// again (UNIX seconds).
    Used { percent: f64, until: Option<i64> },
    /// The client cannot go on, and until when.
    Stop { cause: Cause, until: Option<i64> },
}

/// What `line` of the client named `client` says, if anything.
pub(crate) fn hear(client: &str, line: &str) -> Option<Signal> {
    if client == "claude" {
        claude(&serde_json::from_str(line).ok()?)
    } else {
        codex(line)
    }
}

const fn stop(cause: Cause, until: Option<i64>) -> Signal {
    Signal::Stop { cause, until }
}

/// One object of Claude Code's `stream-json`.
fn claude(event: &Value) -> Option<Signal> {
    let word = |value: &Value| match value.as_str()? {
        "rate_limit" | "billing_error" => Some(stop(Cause::Quota, None)),
        "authentication_failed" | "oauth_org_not_allowed" => Some(stop(Cause::SignIn, None)),
        _ => None,
    };
    match event["type"].as_str()? {
        "rate_limit_event" => {
            let info = &event["rate_limit_info"];
            let until = info["resetsAt"].as_i64();
            let used = info["utilization"].as_f64().map(|share| share * 100.0);
            if info["status"] == "rejected"
                || info["isUsingOverage"] == true
                || used.is_some_and(|percent| percent >= FULL)
            {
                return Some(stop(Cause::Quota, until));
            }
            used.map(|percent| Signal::Used { percent, until })
        }
        // It tries a limited call again by itself; a refused sign-in never
        // gets better by that.
        "system" if event["subtype"] == "api_retry" => word(&event["error"]).filter(|signal| {
            matches!(
                signal,
                Signal::Stop {
                    cause: Cause::SignIn,
                    ..
                }
            )
        }),
        "assistant" => word(&event["error"]),
        "result" if event["is_error"] == true => said(event["result"].as_str()?),
        _ => None,
    }
}

/// One line of `codex exec`'s output for people. Only a line that begins as
/// its errors do counts: a card's text or a thought may say the same words.
fn codex(line: &str) -> Option<Signal> {
    let line = line.trim_start();
    let error = ["ERROR", "Error", "error:", "stream error"]
        .iter()
        .any(|start| line.starts_with(start));
    if error { said(line) } else { None }
}

/// The words both use for a limit and for a sign-in.
fn said(text: &str) -> Option<Signal> {
    let text = text.to_lowercase();
    let any = |words: &[&str]| words.iter().any(|word| text.contains(word));
    if any(&[
        "usage limit",
        "limit reached",
        "hit your limit",
        "out of credits",
    ]) {
        Some(stop(Cause::Quota, None))
    } else if any(&[
        "not logged in",
        "please log in",
        "/login",
        "sign in again",
        "401 unauthorized",
        "invalid api key",
        "oauth token",
        "authentication_failed",
    ]) {
        Some(stop(Cause::SignIn, None))
    } else {
        None
    }
}

/// `line` as a person watching the pane reads it; `None` for one that says
/// them nothing.
pub(crate) fn shown(client: &str, line: &str) -> Option<String> {
    if client != "claude" {
        return Some(line.to_owned());
    }
    let event: Value = serde_json::from_str(line).ok()?;
    match event["type"].as_str()? {
        "assistant" => {
            let parts: Vec<String> = event["message"]["content"]
                .as_array()?
                .iter()
                .filter_map(|part| match part["type"].as_str()? {
                    "text" => part["text"].as_str().map(str::to_owned),
                    "tool_use" => Some(format!("> {} {}", part["name"].as_str()?, part["input"])),
                    _ => None,
                })
                .collect();
            (!parts.is_empty()).then(|| parts.join("\n"))
        }
        "result" => Some(format!("result: {}", event["subtype"])),
        "rate_limit_event" => Some(format!("quota: {}", event["rate_limit_info"])),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_says_its_quota_and_its_sign_in() {
        let event = |info: &str| {
            hear(
                "claude",
                &format!(r#"{{"type":"rate_limit_event","rate_limit_info":{info}}}"#),
            )
        };
        assert_eq!(
            event(r#"{"status":"allowed","utilization":0.5,"resetsAt":9}"#),
            Some(Signal::Used {
                percent: 50.0,
                until: Some(9)
            })
        );
        let full = Some(stop(Cause::Quota, Some(9)));
        assert_eq!(event(r#"{"status":"rejected","resetsAt":9}"#), full);
        assert_eq!(
            event(r#"{"status":"allowed","utilization":0.96,"resetsAt":9}"#),
            full
        );
        // Bought credits are never used.
        assert_eq!(
            event(r#"{"status":"allowed","isUsingOverage":true,"resetsAt":9}"#),
            full
        );
        let retry = |error: &str| {
            hear(
                "claude",
                &format!(r#"{{"type":"system","subtype":"api_retry","error":"{error}"}}"#),
            )
        };
        assert_eq!(retry("rate_limit"), None);
        assert_eq!(
            retry("authentication_failed"),
            Some(stop(Cause::SignIn, None))
        );
        assert_eq!(
            hear(
                "claude",
                r#"{"type":"result","is_error":true,"result":"Claude usage limit reached"}"#
            ),
            Some(stop(Cause::Quota, None))
        );
        assert_eq!(
            hear(
                "claude",
                r#"{"type":"result","is_error":false,"result":"usage limit"}"#
            ),
            None
        );
    }

    #[test]
    fn codex_says_it_in_its_errors_alone() {
        assert_eq!(
            hear(
                "codex",
                "ERROR: You've hit your usage limit. Try again later."
            ),
            Some(stop(Cause::Quota, None))
        );
        assert_eq!(
            hear("codex", "ERROR: 401 Unauthorized"),
            Some(stop(Cause::SignIn, None))
        );
        assert_eq!(hear("codex", "The card says: usage limit reached."), None);
        assert_eq!(hear("codex", "ERROR: stream disconnected"), None);
    }
}
