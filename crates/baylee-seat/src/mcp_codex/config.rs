//! The controller's configuration file (JSON, every path absolute).

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// The official client that plays, and where its sign-in lives. The
/// controller never opens the sign-in: the client does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Client {
    /// `codex exec`, signed in with `ChatGPT` in its `CODEX_HOME`.
    Codex { program: PathBuf, home: PathBuf },
    /// `claude -p`, its `CLAUDE_CONFIG_DIR` of its own, signed in there or
    /// by the long-lived token of `claude setup-token` in the file `token`,
    /// which reaches the client's environment and nothing else.
    Claude {
        program: PathBuf,
        home: PathBuf,
        token: Option<PathBuf>,
    },
}

impl Client {
    /// The program started.
    pub(crate) fn program(&self) -> &Path {
        match self {
            Self::Codex { program, .. } | Self::Claude { program, .. } => program,
        }
    }

    /// Its home directory.
    pub(crate) fn home(&self) -> &Path {
        match self {
            Self::Codex { home, .. } | Self::Claude { home, .. } => home,
        }
    }

    /// Its name, for a person at the pane.
    pub(crate) const fn name(&self) -> &'static str {
        match self {
            Self::Codex { .. } => "codex",
            Self::Claude { .. } => "claude",
        }
    }
}

/// `baylee-mcp-codex play --config <file>`.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "Raw")]
pub(crate) struct Config {
    pub(crate) client: Client,
    pub(crate) model: String,
    pub(crate) effort: String,
    /// Logs, session directories, the tmux socket.
    pub(crate) state_dir: PathBuf,
    /// The `PATH` the client and tmux get.
    pub(crate) path: String,
    /// `null`: the pane runs as a direct child, with no tmux.
    pub(crate) tmux: Option<PathBuf>,
    /// Session directories and tmux sessions kept, the new one included.
    pub(crate) keep_sessions: usize,
    /// Runs of the client one game may use.
    pub(crate) max_runs: u32,
    /// Minutes after which no further run starts.
    pub(crate) max_minutes: u64,
    /// The model's instructions; `null` is the built-in text.
    pub(crate) instructions: Option<String>,
    /// Where the plan's used share is written as the client says it
    /// ([`super::quota`]), shared by every account under one sign-in.
    pub(crate) quota_file: Option<PathBuf>,
}

/// The file as it is written: one client, named by its own fields.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    codex: Option<PathBuf>,
    codex_home: Option<PathBuf>,
    claude: Option<PathBuf>,
    claude_home: Option<PathBuf>,
    claude_token: Option<PathBuf>,
    model: String,
    effort: String,
    state_dir: PathBuf,
    path: String,
    tmux: Option<PathBuf>,
    keep_sessions: usize,
    max_runs: u32,
    max_minutes: u64,
    instructions: Option<String>,
    quota_file: Option<PathBuf>,
}

impl TryFrom<Raw> for Config {
    type Error = String;

    fn try_from(raw: Raw) -> Result<Self, String> {
        let client = match (raw.codex, raw.codex_home, raw.claude, raw.claude_home) {
            (Some(program), Some(home), None, None) if raw.claude_token.is_none() => {
                Client::Codex { program, home }
            }
            (None, None, Some(program), Some(home)) => Client::Claude {
                program,
                home,
                token: raw.claude_token,
            },
            _ => {
                return Err(
                    "name one client: `codex` with `codex_home`, or `claude` with \
                            `claude_home`"
                        .to_owned(),
                );
            }
        };
        let config = Self {
            client,
            model: raw.model,
            effort: raw.effort,
            state_dir: raw.state_dir,
            path: raw.path,
            tmux: raw.tmux,
            keep_sessions: raw.keep_sessions,
            max_runs: raw.max_runs,
            max_minutes: raw.max_minutes,
            instructions: raw.instructions,
            quota_file: raw.quota_file,
        };
        config.fault().map_or(Ok(config), Err)
    }
}

impl Config {
    /// Reads and validates the file.
    pub(crate) fn load(path: &Path) -> anyhow::Result<Self> {
        anyhow::ensure!(path.is_absolute(), "The config path must be absolute.");
        let bytes = std::fs::read(path)
            .map_err(|error| anyhow::anyhow!("Could not read the config: {error}"))?;
        serde_json::from_slice(&bytes).map_err(|error| anyhow::anyhow!("Invalid config: {error}"))
    }

    fn fault(&self) -> Option<String> {
        let token = match &self.client {
            Client::Claude { token, .. } => token.as_deref(),
            Client::Codex { .. } => None,
        };
        let paths = [
            ("client", Some(self.client.program())),
            ("home", Some(self.client.home())),
            ("claude_token", token),
            ("state_dir", Some(self.state_dir.as_path())),
            ("tmux", self.tmux.as_deref()),
            ("quota_file", self.quota_file.as_deref()),
        ];
        if let Some((name, _)) = paths
            .iter()
            .find(|(_, path)| path.is_some_and(|path| !path.is_absolute()))
        {
            return Some(format!("Config `{name}` must be an absolute path."));
        }
        let word = |text: &str| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        };
        [
            (word(&self.model), "`model` is empty or has odd characters"),
            (
                word(&self.effort),
                "`effort` is empty or has odd characters",
            ),
            (!self.path.trim().is_empty(), "`path` is empty"),
            (
                self.keep_sessions >= 1,
                "`keep_sessions` must be at least 1",
            ),
            (self.max_runs >= 1, "`max_runs` must be at least 1"),
            (self.max_minutes >= 1, "`max_minutes` must be at least 1"),
        ]
        .iter()
        .find(|(fine, _)| !fine)
        .map(|(_, why)| format!("Config {why}."))
    }
}

#[cfg(test)]
pub(crate) fn sample(state_dir: &Path) -> Config {
    Config {
        client: Client::Codex {
            program: "/usr/bin/codex".into(),
            home: "/var/lib/baylee-ai/gpt-terra/codex".into(),
        },
        model: "gpt-6.1-terra".into(),
        effort: "low".into(),
        state_dir: state_dir.into(),
        path: "/usr/local/bin:/usr/bin:/bin".into(),
        tmux: None,
        keep_sessions: 5,
        max_runs: 3,
        max_minutes: 90,
        instructions: None,
        quota_file: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"{"codex":"/usr/bin/codex","codex_home":"/h/codex","model":"gpt-6.1-terra","effort":"low","state_dir":"/h/s","path":"/usr/bin:/bin","tmux":"/usr/bin/tmux","keep_sessions":5,"max_runs":3,"max_minutes":90,"instructions":null}"#;

    fn parse(text: &str) -> Result<Config, serde_json::Error> {
        serde_json::from_str(text)
    }

    #[test]
    fn a_complete_config_is_accepted() {
        assert!(parse(GOOD).is_ok());
        assert!(parse(&GOOD.replace("\"/usr/bin/tmux\"", "null")).is_ok());
    }

    #[test]
    fn one_client_plays_and_names_its_own_home() {
        let claude = GOOD
            .replace("\"codex\":", "\"claude\":")
            .replace("codex_home", "claude_home");
        let config = parse(&claude).unwrap();
        assert_eq!(config.client.name(), "claude");
        let with = claude.replace("\"model\"", "\"claude_token\":\"/c/token\",\"model\"");
        assert!(matches!(
            parse(&with).unwrap().client,
            Client::Claude { token: Some(_), .. }
        ));
        // Both, neither, a token for the other, a home without its client.
        let both = GOOD.replace("\"model\"", "\"claude\":\"/c\",\"model\"");
        assert!(parse(&both).is_err());
        assert!(parse(&GOOD.replace("codex_home", "claude_home")).is_err());
        assert!(parse(&GOOD.replace("\"model\"", "\"claude_token\":\"/t\",\"model\"")).is_err());
    }

    #[test]
    fn a_relative_path_an_unknown_field_or_a_zero_limit_is_refused() {
        assert!(parse(&GOOD.replace("/h/s", "state")).is_err());
        assert!(parse(&GOOD.replace("\"/usr/bin/tmux\"", "\"tmux\"")).is_err());
        assert!(parse(&GOOD.replace("\"low\"", "\"low\\\" -c x\"")).is_err());
        assert!(parse(&GOOD.replace("\"max_runs\":3", "\"max_runs\":0")).is_err());
        assert!(parse(&GOOD.replace("\"keep_sessions\":5", "\"keep_sessions\":0")).is_err());
        assert!(parse(&GOOD.replace("\"low\"", "\"low\",\"extra\":1")).is_err());
    }
}
