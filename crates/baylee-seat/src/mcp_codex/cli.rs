//! The command line: `play --config <file>`, `ask --config <file>`, `quota
//! --config <file>` and `pane <session-dir>`.

use super::{Config, ask, pane, play, quota};
use clap::{Parser, Subcommand};
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(
    name = "baylee-mcp-codex",
    about = "A trusted Ranked MCP controller that lets Codex or Claude Code play a seat"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Controls one game: reads the invitation from stdin and exits 1 when
    /// the client can no longer carry the game, saying on stdout why no other
    /// game can be either, where it knows.
    Play {
        /// The controller's JSON configuration (absolute path).
        #[arg(long)]
        config: PathBuf,
    },
    /// Answers one question outside a game: a JSON line with `system` and
    /// `text` on stdin, the answer on stdout. The client has no tool.
    Ask {
        /// The controller's JSON configuration (absolute path).
        #[arg(long)]
        config: PathBuf,
    },
    /// Asks the client how much of its plan is used and keeps it in the
    /// configuration's `quota_file`. Exits 1 where the client cannot say.
    Quota {
        /// The controller's JSON configuration (absolute path).
        #[arg(long)]
        config: PathBuf,
    },
    /// Internal: runs inside the tmux pane of one game.
    Pane {
        /// The game's session directory.
        session_dir: PathBuf,
    },
}

/// The program's entry.
pub fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Play { config } => play::run(
            &config,
            &mut std::io::stdin().lock(),
            play::Timing::default(),
        )
        .map_err(|stopped| told(&stopped)),
        Command::Ask { config } => ask::run(&config, &mut std::io::stdin().lock())
            .map(|answer| println!("{answer}"))
            .map_err(|stopped| told(&stopped)),
        Command::Quota { config } => Config::load(&config).and_then(|config| {
            quota::read(&config)
                .map(|quota| println!("{:.0} %", quota.used_percent))
                .ok_or_else(|| anyhow::anyhow!("The client does not say it."))
        }),
        Command::Pane { session_dir } => pane::run(&session_dir),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // `play`'s own errors are in its log; stderr is null under the
            // runner and shows in a terminal.
            eprintln!("baylee-mcp-codex: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Prints why no other match can be played either, where the client said so
/// ([`play::Stopped::line`]).
fn told(stopped: &play::Stopped) -> anyhow::Error {
    if let Some(line) = stopped.line() {
        println!("{line}");
    }
    anyhow::anyhow!("{stopped}")
}
