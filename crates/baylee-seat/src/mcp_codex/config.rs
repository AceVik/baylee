//! The controller's configuration file (JSON, every path absolute).

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// `baylee-mcp-codex play --config <file>`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Config {
    /// The official Codex client.
    pub(crate) codex: PathBuf,
    /// Codex's `CODEX_HOME`: the `ChatGPT` sign-in lives here.
    pub(crate) codex_home: PathBuf,
    pub(crate) model: String,
    pub(crate) effort: String,
    /// Logs, session directories, the tmux socket.
    pub(crate) state_dir: PathBuf,
    /// The `PATH` Codex and tmux get.
    pub(crate) path: String,
    /// `null`: the pane runs as a direct child, with no tmux.
    pub(crate) tmux: Option<PathBuf>,
    /// Session directories and tmux sessions kept, the new one included.
    pub(crate) keep_sessions: usize,
    /// Codex runs one game may use.
    pub(crate) max_runs: u32,
    /// Minutes after which no further run starts.
    pub(crate) max_minutes: u64,
    /// The model's instructions; `null` is the built-in text.
    pub(crate) instructions: Option<String>,
}

impl Config {
    /// Reads and validates the file.
    pub(crate) fn load(path: &Path) -> anyhow::Result<Self> {
        anyhow::ensure!(path.is_absolute(), "The config path must be absolute.");
        let bytes = std::fs::read(path)
            .map_err(|error| anyhow::anyhow!("Could not read the config: {error}"))?;
        let config: Self = serde_json::from_slice(&bytes)
            .map_err(|error| anyhow::anyhow!("Invalid config: {error}"))?;
        config.validate()?;
        Ok(config)
    }

    pub(crate) fn validate(&self) -> anyhow::Result<()> {
        for (name, path) in [
            ("codex", Some(&self.codex)),
            ("codex_home", Some(&self.codex_home)),
            ("state_dir", Some(&self.state_dir)),
            ("tmux", self.tmux.as_ref()),
        ] {
            if let Some(path) = path {
                anyhow::ensure!(
                    path.is_absolute(),
                    "Config `{name}` must be an absolute path."
                );
            }
        }
        let word = |text: &str| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        };
        anyhow::ensure!(
            word(&self.model),
            "Config `model` is empty or has odd characters."
        );
        anyhow::ensure!(
            word(&self.effort),
            "Config `effort` is empty or has odd characters."
        );
        anyhow::ensure!(!self.path.trim().is_empty(), "Config `path` is empty.");
        anyhow::ensure!(
            self.keep_sessions >= 1,
            "Config `keep_sessions` must be at least 1."
        );
        anyhow::ensure!(self.max_runs >= 1, "Config `max_runs` must be at least 1.");
        anyhow::ensure!(
            self.max_minutes >= 1,
            "Config `max_minutes` must be at least 1."
        );
        Ok(())
    }
}

#[cfg(test)]
pub(crate) fn sample(state_dir: &Path) -> Config {
    Config {
        codex: "/usr/bin/codex".into(),
        codex_home: "/var/lib/baylee-ai/gpt-terra/codex".into(),
        model: "gpt-6.1-terra".into(),
        effort: "low".into(),
        state_dir: state_dir.into(),
        path: "/usr/local/bin:/usr/bin:/bin".into(),
        tmux: None,
        keep_sessions: 5,
        max_runs: 3,
        max_minutes: 90,
        instructions: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"{"codex":"/usr/bin/codex","codex_home":"/h/codex","model":"gpt-6.1-terra","effort":"low","state_dir":"/h/s","path":"/usr/bin:/bin","tmux":"/usr/bin/tmux","keep_sessions":5,"max_runs":3,"max_minutes":90,"instructions":null}"#;

    fn parse(text: &str) -> anyhow::Result<Config> {
        let config: Config = serde_json::from_str(text)?;
        config.validate()?;
        Ok(config)
    }

    #[test]
    fn a_complete_config_is_accepted() {
        assert!(parse(GOOD).is_ok());
        assert!(parse(&GOOD.replace("\"/usr/bin/tmux\"", "null")).is_ok());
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
