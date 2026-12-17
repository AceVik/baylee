//! What a language model over MCP is handed: the seat worker's bootstrap
//! document, the controller's invitation, and the enrollment code that ties
//! them. None of it is ever logged or put in an argument or a variable.

use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

/// The line the worker prints on stderr once it listens.
const READY: &str = "BAYLEE_HOSTED_MCP_READY=";
/// How long a worker's bootstrap stays valid.
pub const LIFETIME_SECS: u64 = 6 * 60 * 60;

/// Lowercase hex of `bytes`.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// A fresh enrollment code (32 random bytes, 64 hex digits) and its SHA-256
/// in lowercase hex.
///
/// # Errors
/// When the system has no randomness.
pub fn enrollment() -> Result<(String, String)> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("no randomness: {e}"))?;
    let code = hex(&bytes);
    let digest = digest(&code);
    Ok((code, digest))
}

/// The SHA-256 of `code` in lowercase hex.
#[must_use]
pub fn digest(code: &str) -> String {
    hex(&Sha256::digest(code.as_bytes()))
}

/// Now as Unix seconds.
///
/// # Errors
/// When the clock is before 1970.
pub fn now_unix() -> Result<u64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("the clock is before 1970")?
        .as_secs())
}

/// What the bootstrap says about the seat and who plays it.
pub struct Inputs<'a> {
    /// The gateway's base address without a trailing slash.
    pub gateway: &'a str,
    /// The table's game id.
    pub game: &'a str,
    /// The chair.
    pub seat: usize,
    /// The chair's bearer from `POST …/mcp`. A secret.
    pub chair_token: &'a str,
    /// SHA-256 of the enrollment code.
    pub enrollment_sha256: &'a str,
    /// Unix second the bootstrap expires.
    pub expires_unix: u64,
    /// Whether reports are forwarded to the gateway.
    pub forward_reports: bool,
    /// The tool that runs the model.
    pub tool: &'a str,
    /// The model.
    pub model: &'a str,
    /// The effort, empty when none.
    pub effort: &'a str,
}

/// The one JSON document the unsupervised worker reads from its stdin.
#[must_use]
pub fn bootstrap(seat: &Inputs<'_>) -> Value {
    json!({
        "upstream": format!("{}/", seat.gateway.trim_end_matches('/')),
        "bind": "127.0.0.1:0",
        "game_id": seat.game,
        "seat": seat.seat,
        "chair_token": seat.chair_token,
        "enrollment_sha256": seat.enrollment_sha256,
        "expires_unix": seat.expires_unix,
        "forward_reports": seat.forward_reports,
        "declared": {"provider": seat.tool, "model": seat.model, "effort": seat.effort},
        // The job chose the chair's deck: the worker says ready once the
        // controller enrolled, so the model need not call `seat_ready`.
        "operator_ready": true,
    })
}

/// The controller's one line on stdin, newline included.
#[must_use]
pub fn invitation(port: u16, code: &str) -> String {
    let line = json!({
        "mcp_url": format!("http://127.0.0.1:{port}/mcp/seat"),
        "enrollment_url": format!("http://127.0.0.1:{port}/mcp/seat/enroll"),
        "enrollment_token": code,
    });
    format!("{line}\n")
}

/// The port a worker's stderr line announces, if it is the ready line.
#[must_use]
pub fn ready_port(line: &str) -> Option<u16> {
    line.trim().strip_prefix(READY)?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_enrollment_is_64_hex_with_its_digest() {
        let (code, sha) = enrollment().unwrap();
        assert_eq!(code.len(), 64);
        assert!(
            code.bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        );
        assert_eq!(sha.len(), 64);
        assert_eq!(sha, digest(&code));
        assert_ne!(enrollment().unwrap().0, code);
        // SHA-256 of "abc".
        assert_eq!(
            digest("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn the_bootstrap_has_the_worker_s_fields() {
        let v = bootstrap(&Inputs {
            gateway: "https://g.example.org",
            game: "g",
            seat: 1,
            chair_token: "tok",
            enrollment_sha256: "sha",
            expires_unix: 99,
            forward_reports: true,
            tool: "codex",
            model: "m",
            effort: "",
        });
        assert_eq!(v["upstream"], "https://g.example.org/");
        assert_eq!(v["bind"], "127.0.0.1:0");
        assert_eq!(v["seat"], 1);
        assert_eq!(v["chair_token"], "tok");
        assert_eq!(v["expires_unix"], 99);
        assert_eq!(v["forward_reports"], true);
        assert_eq!(v["declared"]["provider"], "codex");
        assert_eq!(v["declared"]["effort"], "");
        assert_eq!(v["operator_ready"], true);
        assert_eq!(v.as_object().unwrap().len(), 10);
    }

    #[test]
    fn the_invitation_is_one_line() {
        let line = invitation(4321, "code");
        assert!(line.ends_with('\n') && line.matches('\n').count() == 1);
        let v: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(v["mcp_url"], "http://127.0.0.1:4321/mcp/seat");
        assert_eq!(v["enrollment_url"], "http://127.0.0.1:4321/mcp/seat/enroll");
        assert_eq!(v["enrollment_token"], "code");
    }

    #[test]
    fn the_ready_line_is_recognised() {
        assert_eq!(ready_port("BAYLEE_HOSTED_MCP_READY=4000\n"), Some(4000));
        assert_eq!(ready_port("listening"), None);
        assert_eq!(ready_port("BAYLEE_HOSTED_MCP_READY=x"), None);
    }
}
