//! `baylee-mcp-codex`: the operator's trusted Ranked MCP controller that lets
//! the official Codex client (`codex exec`) play one game as an MCP client of
//! one seat, each game in its own named tmux session
//! (`docs/llm-seat.md` §"Ranked MCP controller").
//!
//! The runner starts [`play`] with an empty environment, a loopback
//! invitation on stdin and no output. [`play`] enrolls, opens a session
//! directory and a tmux session whose pane runs [`pane`], hands the pane the
//! seat's bearer over a Unix socket (never a file, an argument or the
//! environment of a process that is not Codex), and decides after every Codex
//! run whether to start another. It never exits 0 by itself: the runner ends
//! it when the game is over, and any exit before that hands the seat to the
//! house.

mod argv;
mod config;
mod invitation;
mod log;
mod prune;
mod stamp;

#[cfg(unix)]
mod cli;
#[cfg(unix)]
mod pane;
#[cfg(unix)]
mod play;
#[cfg(unix)]
mod session;

pub(crate) use config::Config;

#[cfg(unix)]
pub use cli::main;

/// The program says it is unsupported on this platform and exits 2.
#[cfg(not(unix))]
#[must_use]
pub fn main() -> std::process::ExitCode {
    eprintln!("baylee-mcp-codex needs a Unix system (Unix sockets, tmux).");
    std::process::ExitCode::from(2)
}
