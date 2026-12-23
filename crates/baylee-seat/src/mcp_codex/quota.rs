//! How much of a sign-in's plan is used: asked of Codex before and during a
//! game, and kept in one small file every account under the sign-in reads.
//! The client answers from its own sign-in; nothing of it is read here.

use super::{Client, Config, session};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    io::{BufRead as _, BufReader, Write as _},
    path::Path,
    process::{Command, Stdio},
    sync::mpsc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// How long the client may take to say it.
const PATIENCE: Duration = Duration::from_secs(20);

/// The used share of a plan, as the file holds it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quota {
    /// In percent, of whichever of the plan's windows is fullest.
    pub used_percent: f64,
    /// When that window is empty again, UNIX seconds.
    pub until: Option<i64>,
    /// When it was read, UNIX seconds.
    pub at: i64,
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_secs()).ok())
        .unwrap_or_default()
}

/// Keeps `percent` in `file`, whole or not at all. One that cannot be
/// written costs no game.
pub(crate) fn note(file: Option<&Path>, percent: f64, until: Option<i64>) {
    let Some(file) = file else { return };
    let quota = Quota {
        used_percent: percent,
        until,
        at: now(),
    };
    if let Ok(text) = serde_json::to_vec(&quota) {
        let _ = crate::deckbuild::facts::write_whole(file, &text);
    }
}

/// Asks the client and keeps the answer; `None` where it cannot say (Claude
/// Code says it only while it plays, [`super::signals`]).
pub(crate) fn read(config: &Config) -> Option<Quota> {
    let Client::Codex { program, .. } = &config.client else {
        return None;
    };
    let mut child = Command::new(program)
        .arg("app-server")
        .env_clear()
        .envs(session::environment(config))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut input = child.stdin.take()?;
    let output = child.stdout.take()?;
    let (send, answered) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if message["id"] == 1 {
                let _ = send.send(message);
                return;
            }
        }
    });
    let asked = [
        json!({"id": 0, "method": "initialize", "params": {"clientInfo": {
            "name": "baylee-ranked", "title": null, "version": "1"
        }}}),
        json!({"method": "initialized"}),
        json!({"id": 1, "method": "account/rateLimits/read"}),
    ]
    .iter()
    .try_for_each(|message| writeln!(input, "{message}"))
    .and_then(|()| input.flush());
    let answer = asked
        .ok()
        .and_then(|()| answered.recv_timeout(PATIENCE).ok());
    let _ = child.kill();
    let _ = child.wait();
    let (percent, until) = fullest(&answer?["result"]["rateLimits"])?;
    note(config.quota_file.as_deref(), percent, until);
    Some(Quota {
        used_percent: percent,
        until,
        at: now(),
    })
}

/// The fullest of the windows a plan has.
fn fullest(limits: &Value) -> Option<(f64, Option<i64>)> {
    ["primary", "secondary"]
        .iter()
        .filter_map(|window| {
            let window = &limits[*window];
            Some((window["usedPercent"].as_f64()?, window["resetsAt"].as_i64()))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp_codex::config::sample;
    use std::os::unix::fs::PermissionsExt as _;

    #[test]
    fn the_fullest_window_counts() {
        let limits = json!({
            "primary": {"usedPercent": 12.0, "windowDurationMins": 300, "resetsAt": 5},
            "secondary": {"usedPercent": 91.0, "windowDurationMins": 10080, "resetsAt": 7},
            "credits": {"hasCredits": true}
        });
        assert_eq!(fullest(&limits), Some((91.0, Some(7))));
        assert_eq!(fullest(&json!({"primary": null})), None);
    }

    #[test]
    fn codex_is_asked_and_the_answer_kept() {
        let dir = std::env::temp_dir().join(format!("bmc-quota-{}", std::process::id()));
        session::private_dir(&dir).unwrap();
        let program = dir.join("codex");
        std::fs::write(
            &program,
            "#!/bin/sh\n[ \"$1\" = app-server ] || exit 1\nread a; read b; read c\n\
             echo '{\"id\":0,\"result\":{}}'\n\
             echo '{\"id\":1,\"result\":{\"rateLimits\":{\"primary\":{\"usedPercent\":40,\"resetsAt\":9},\"secondary\":null}}}'\n\
             cat > /dev/null\n",
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut config = sample(&dir);
        config.client = Client::Codex {
            program,
            home: dir.clone(),
        };
        config.quota_file = Some(dir.join("quota.json"));
        let quota = read(&config).unwrap();
        assert_eq!((quota.used_percent, quota.until), (40.0, Some(9)));
        let kept: Quota =
            serde_json::from_slice(&std::fs::read(dir.join("quota.json")).unwrap()).unwrap();
        assert_eq!(kept.used_percent, 40.0);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
