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

// All of it is Unix-only (Unix sockets, tmux), the helpers too: on Windows
// they were built, unused, into the seat bridge, 27 dead-code warnings.
#[cfg(unix)]
mod argv;
#[cfg(unix)]
mod cli;
#[cfg(unix)]
mod config;
#[cfg(unix)]
mod invitation;
#[cfg(unix)]
mod log;
#[cfg(unix)]
mod pane;
#[cfg(unix)]
mod play;
#[cfg(unix)]
mod prune;
#[cfg(unix)]
mod session;
#[cfg(unix)]
mod stamp;

#[cfg(unix)]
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
