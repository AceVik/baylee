//! Read-only experiment observation that records one durable terminal finding.
pub(crate) mod state;
#[cfg(test)]
mod tests;

use crate::{
    files,
    process::{self, Identity},
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Component, Path};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Config {
    root: String,
    /// The chat a watch armed before 08.12.2026 named: read so such a
    /// configuration still parses, and used for nothing.
    #[serde(default, rename = "thread", skip_serializing)]
    _thread: Option<String>,
    controller: Identity,
    success_phases: Vec<String>,
    artifacts: Vec<String>,
    poll_seconds: f64,
    error_polls: u64,
    death_polls: u64,
}

fn validate(config: &Config, root: &Path) -> Result<()> {
    ensure!(
        Path::new(&config.root).canonicalize()? == root.canonicalize()?,
        "watch root binding mismatch"
    );
    ensure!(
        !config.success_phases.is_empty()
            && config.poll_seconds.is_finite()
            && config.poll_seconds >= 1.0
            && config.error_polls >= 2
            && config.death_polls >= 2,
        "invalid watch phases or confirmation bounds"
    );
    for name in &config.artifacts {
        ensure!(
            !name.is_empty()
                && Path::new(name)
                    .components()
                    .all(|v| matches!(v, Component::Normal(_))),
            "invalid artifact-relative name"
        );
    }
    Ok(())
}

/// Arm one immutable watch from JSON configuration matching the legacy watcher.
/// # Errors
/// Rejects invalid configuration, dead/recycled owners or conflicting prior watches.
pub fn arm(root: &Path, config: &Value) -> Result<()> {
    let parsed: Config = serde_json::from_value(config.clone())?;
    validate(&parsed, root)?;
    ensure!(
        process::identity(parsed.controller.pid).as_ref() == Some(&parsed.controller),
        "controller is not live; refusing to arm"
    );
    let directory = root.join("watchdog");
    let _lock = files::lock(&directory.join("lock"))?;
    let path = directory.join("config.json");
    if path.exists() {
        ensure!(
            files::read_json(&path)? == *config,
            "watcher already armed differently"
        );
        return Ok(());
    }
    files::atomic_json(&directory.join("state.json"), &json!({}))?;
    files::atomic_json(&path, &config)
}

/// Inspect a run once and record its finding, durably and once, after its
/// terminal evidence is ready. No chat is woken and no agent CLI is called
/// (owner, 08.12.2026): the finding is `watchdog/finding.json`, which a reader
/// (or `monitor_ops4`) finds, and the one-shot unit stops on it.
/// # Errors
/// Rejects corrupt configuration/state.
pub fn check(root: &Path) -> Result<String> {
    check_with(root, files::unix_time()?, process::identity)
}

fn check_with(root: &Path, now: f64, identity: impl Fn(u32) -> Option<Identity>) -> Result<String> {
    let directory = root.join("watchdog");
    let lock = files::lock(&directory.join("lock"));
    let _lock = match lock {
        Ok(lock) => lock,
        Err(error)
            if error.chain().any(|e| {
                e.downcast_ref::<std::fs::TryLockError>()
                    .is_some_and(|v| matches!(v, std::fs::TryLockError::WouldBlock))
            }) =>
        {
            return Ok("busy".into());
        }
        Err(error) => return Err(error),
    };
    let raw = files::read_json(&directory.join("config.json"))?;
    let config: Config = serde_json::from_value(raw.clone())?;
    validate(&config, root)?;
    let state_path = directory.join("state.json");
    let mut state = files::read_json(&state_path)?;
    ensure!(
        state.is_object(),
        "watcher state corrupted; preserve the finding"
    );
    // A watch that delivered a wake before 08.12.2026 left its record under
    // `delivered`: it is a finding already, and is kept as one.
    for key in ["found", "delivered"] {
        if !state[key].is_null() {
            files::atomic_json(&directory.join("finding.json"), &state[key])?;
            return Ok("found".into());
        }
    }
    if now < state["next_check"].as_f64().unwrap_or(0.0) {
        return Ok("waiting".into());
    }
    state["next_check"] = json!(now + config.poll_seconds);
    let result = files::read_json(&root.join("status.json")).and_then(|v| {
        ensure!(
            v.is_object() && v["phase"].is_string(),
            "status must have a string phase"
        );
        Ok(v)
    });
    let (status, error) = match result {
        Ok(value) => {
            state["status_errors"] = json!(0);
            (value, None)
        }
        Err(error) => {
            state["status_errors"] = json!(state["status_errors"].as_u64().unwrap_or(0) + 1);
            (Value::Null, Some(error.to_string()))
        }
    };
    let live = identity(config.controller.pid).as_ref() == Some(&config.controller);
    state["dead_polls"] = json!(if live {
        0
    } else {
        state["dead_polls"].as_u64().unwrap_or(0) + 1
    });
    let Some(finding) = state::finding(&config, &state, &status, error.as_deref()) else {
        files::atomic_json(&state_path, &state)?;
        return Ok(if live { "running" } else { "confirming-exit" }.into());
    };
    state["found"] = json!({
        "event_id": state::event_id(&raw)?,
        "at": now,
        "root": config.root,
        "finding": finding,
        "status": status,
        "status_error": error,
    });
    files::atomic_json(&state_path, &state)?;
    files::atomic_json(&directory.join("finding.json"), &state["found"])?;
    Ok("found".into())
}
