//! The command line: `play --config <file>` and `pane <session-dir>`.

use super::{pane, play};
use clap::{Parser, Subcommand};
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(
    name = "baylee-mcp-codex",
    about = "A trusted Ranked MCP controller that lets Codex play a seat"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Controls one game: reads the invitation from stdin and exits 1 when
    /// Codex can no longer carry the game.
    Play {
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
        ),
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
