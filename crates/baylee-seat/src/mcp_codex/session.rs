//! One game's session directory: what the pane reads to start the client.

use super::{Client, Config, argv, stamp};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _},
    path::{Path, PathBuf},
    time::SystemTime,
};
use zeroize::Zeroizing;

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
    /// The client that plays, by name ([`Client::name`]).
    pub(crate) client: String,
    /// The file whose first line signs Claude Code in: read by the pane when
    /// it starts the client, for the client's environment alone.
    #[serde(default)]
    pub(crate) token_file: Option<PathBuf>,
    /// Where the plan's used share is kept ([`super::quota`]).
    #[serde(default)]
    pub(crate) quota_file: Option<PathBuf>,
}

/// What `config`'s client finds in its environment, no secret among it.
pub(crate) fn environment(config: &Config) -> BTreeMap<String, String> {
    let home = config.client.home().to_string_lossy().into_owned();
    let own: Vec<(&str, &str)> = match config.client {
        Client::Codex { .. } => vec![("CODEX_HOME", &home)],
        Client::Claude { .. } => vec![
            ("CLAUDE_CONFIG_DIR", &home),
            // Nothing but what the game needs leaves the machine, and the
            // program stays the one that was installed.
            ("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1"),
            ("DISABLE_AUTOUPDATER", "1"),
            ("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1"),
            ("MCP_TOOL_TIMEOUT", "60000"),
        ],
    };
    [
        ("PATH", config.path.as_str()),
        ("HOME", &home),
        ("TERM", "xterm-256color"),
        ("LANG", "C.UTF-8"),
    ]
    .into_iter()
    .chain(own)
    .map(|(key, value)| (key.to_owned(), value.to_owned()))
    .collect()
}

/// The variable Claude Code reads its long-lived sign-in from.
pub(crate) const TOKEN_VAR: &str = "CLAUDE_CODE_OAUTH_TOKEN";

/// The sign-in in `file`, its first line, for the client's environment and
/// nothing else.
pub(crate) fn token(file: &Path) -> anyhow::Result<Zeroizing<String>> {
    let text = Zeroizing::new(
        std::fs::read_to_string(file)
            .map_err(|_| anyhow::anyhow!("The client's sign-in file could not be read."))?,
    );
    let line = text.lines().next().unwrap_or_default().trim();
    anyhow::ensure!(!line.is_empty(), "The client's sign-in file is empty.");
    Ok(Zeroizing::new(line.to_owned()))
}

/// The file `config`'s client is signed in by, where it has one.
pub(crate) fn token_file(config: &Config) -> Option<PathBuf> {
    match &config.client {
        Client::Claude { token, .. } => token.clone(),
        Client::Codex { .. } => None,
    }
}

/// A private directory (0700), with its parents.
pub(crate) fn private_dir(path: &Path) -> std::io::Result<()> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
}

pub(crate) fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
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
    let servers = dir.join("mcp.json");
    write_private(
        &servers,
        argv::claude_servers(Some(mcp_url)).to_string().as_bytes(),
    )?;
    let name = format!("mcp-{id}");
    let files = argv::Files {
        work: &work,
        instructions: &instructions,
        servers: &servers,
    };
    let launch = Launch {
        name: name.clone(),
        argv: argv::play(config, &files, mcp_url),
        env: environment(config),
        cwd: work,
        first_prompt: argv::FIRST_PROMPT.to_owned(),
        continue_prompt: argv::CONTINUE_PROMPT.to_owned(),
        client: config.client.name().to_owned(),
        token_file: token_file(config),
        quota_file: config.quota_file.clone(),
    };
    write_private(
        &dir.join("launch.json"),
        &serde_json::to_vec_pretty(&launch)?,
    )?;
    Ok(Session { name, dir })
}
