//! One game's session directory: what the pane reads to start Codex.

use super::{Config, argv, stamp};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _},
    path::{Path, PathBuf},
    time::SystemTime,
};

/// `<state_dir>/sessions/<stamp>-<port>`.
pub(crate) struct Session {
    /// The tmux session's name, `mcp-<stamp>-<port>`.
    pub(crate) name: String,
    pub(crate) dir: PathBuf,
}

impl Session {
    pub(crate) fn socket(&self) -> PathBuf {
        self.dir.join("ctl.sock")
    }
}

/// `launch.json`: everything the pane needs but the bearer.
#[derive(Serialize, Deserialize)]
pub(crate) struct Launch {
    pub(crate) name: String,
    pub(crate) argv: Vec<String>,
    pub(crate) env: BTreeMap<String, String>,
    pub(crate) cwd: PathBuf,
    pub(crate) first_prompt: String,
    pub(crate) continue_prompt: String,
}

/// A private directory (0700), with its parents.
pub(crate) fn private_dir(path: &Path) -> std::io::Result<()> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
}

fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)
}

/// Creates the session directory with its `work/`, `instructions.md` (with
/// the `guidance` of the account's administrator after them) and
/// `launch.json`.
pub(crate) fn create(
    config: &Config,
    mcp_url: &str,
    port: u16,
    now: SystemTime,
    guidance: Option<&str>,
) -> anyhow::Result<Session> {
    let sessions = config.state_dir.join("sessions");
    private_dir(&sessions)?;
    let id = format!("{}-{port}", stamp::compact(now));
    let dir = sessions.join(&id);
    std::fs::DirBuilder::new().mode(0o700).create(&dir)?;
    let work = dir.join("work");
    std::fs::DirBuilder::new().mode(0o700).create(&work)?;
    let instructions = dir.join("instructions.md");
    let own = config.instructions.as_deref().unwrap_or(argv::INSTRUCTIONS);
    write_private(
        &instructions,
        format!("{own}{}", guidance.unwrap_or_default()).as_bytes(),
    )?;
    let name = format!("mcp-{id}");
    let home = config.codex_home.to_string_lossy().into_owned();
    let launch = Launch {
        name: name.clone(),
        argv: argv::codex_argv(config, &work, &instructions, mcp_url),
        env: [
            ("PATH", config.path.clone()),
            ("HOME", home.clone()),
            ("CODEX_HOME", home),
            ("TERM", "xterm-256color".to_owned()),
            ("LANG", "C.UTF-8".to_owned()),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect(),
        cwd: work,
        first_prompt: argv::FIRST_PROMPT.to_owned(),
        continue_prompt: argv::CONTINUE_PROMPT.to_owned(),
    };
    write_private(
        &dir.join("launch.json"),
        &serde_json::to_vec_pretty(&launch)?,
    )?;
    Ok(Session { name, dir })
}
