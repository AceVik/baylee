//! Read-only controller/round monitoring, preserving the findings ledger.
mod maintenance;
mod runs;
#[cfg(test)]
mod tests;
mod transitions;

use crate::{
    files,
    process::{self, Identity},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;

fn object(path: &Path) -> Option<Value> {
    files::read_json(path).ok().filter(Value::is_object)
}
fn token(value: &Value) -> Result<String> {
    Ok(files::hex(&Sha256::digest(
        crate::watch::state::canonical(value)?.as_bytes(),
    ))[..16]
        .to_owned())
}
fn identity(value: &Value) -> Option<Identity> {
    let parsed: Identity = serde_json::from_value(value.clone()).ok()?;
    (parsed.pid > 1 && !parsed.boot_id.is_empty()).then_some(parsed)
}
fn event(state: &mut Value, id: &str, root: &str, finding: &str, detail: Value) {
    if [&state["pending"], &state["delivered"], &state["recorded"]]
        .iter()
        .all(|ledger| ledger.get(id).is_none())
    {
        let mut item = json!({"root":root,"finding":finding});
        item["detail"] = detail;
        state["pending"][id] = item;
    }
}

/// Check configured runs once. Never changes a training or collection controller.
/// A finding is recorded once in `state.json` under `recorded` (the ledger a
/// reader looks at) and said in the check's answer, never sent anywhere: no
/// Baylee program wakes a chat or calls an agent CLI since 08.12.2026.
/// # Errors
/// Refuses malformed state/configuration rather than losing recorded findings.
pub fn check(root: &Path) -> Result<String> {
    check_with(root, files::unix_time()?, process::identity)
}

fn check_with(root: &Path, now: f64, current: impl Fn(u32) -> Option<Identity>) -> Result<String> {
    let _lock = match files::lock(&root.join("lock")) {
        Ok(lock) => lock,
        Err(error)
            if error.chain().any(|e| {
                e.downcast_ref::<std::fs::TryLockError>()
                    .is_some_and(|e| matches!(e, std::fs::TryLockError::WouldBlock))
            }) =>
        {
            return Ok("busy".into());
        }
        Err(error) => return Err(error),
    };
    let config = files::read_json(&root.join("config.json"))?;
    let state_path = root.join("state.json");
    let mut state = if state_path.exists() {
        files::read_json(&state_path)?
    } else {
        json!({})
    };
    ensure!(
        state.is_object(),
        "corrupt monitor state; preserve the findings ledger"
    );
    for key in ["pending", "delivered", "recorded", "observed"] {
        if state.get(key).is_none() {
            state[key] = json!({});
        }
        ensure!(state[key].is_object(), "corrupt monitor {key} ledger");
    }
    if now < state["next_check"].as_f64().unwrap_or(0.0) {
        return Ok("waiting".into());
    }
    state["next_check"] = json!(now + config["poll_seconds"].as_f64().unwrap_or(30.0).max(1.0));
    for name in ["training", "terra", "cpu_review"] {
        runs::observe(&config[name], name, &mut state, now, &current)?;
    }
    for prefix in ["flash-transition", "lane9-resume"] {
        transitions::observe(root, prefix, &mut state, now, &current)?;
    }
    transitions::probe(&config["flash_probe"], &mut state, now, &current);
    maintenance::observe(&config["maintenance"], &mut state, &current)?;
    let said = record(&mut state, now)?;
    files::atomic_json(&state_path, &state)?;
    Ok(if said.is_empty() {
        "checked".into()
    } else {
        format!("checked; recorded: {}", said.join("; "))
    })
}

/// Moves the findings this check raised from `pending` into the `recorded`
/// ledger, stamped with the time, and returns each as a line to say once.
fn record(state: &mut Value, now: f64) -> Result<Vec<String>> {
    let pending = state["pending"]
        .as_object()
        .context("pending object")?
        .clone();
    let mut said = Vec::new();
    for (id, mut item) in pending {
        said.push(format!(
            "{id}: {}",
            item["finding"].as_str().unwrap_or("finding")
        ));
        item["at"] = json!(now);
        state["recorded"][&id] = item;
    }
    state["pending"] = json!({});
    Ok(said)
}
