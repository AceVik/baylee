//! Original art generation.

mod diagrams;
mod glb;
mod lantern;
mod table;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Parser;

#[derive(Parser)]
#[command(
    name = "art",
    about = "The lantern's geometry, what the lobby's table is cut into, and the documentation's pictures"
)]
struct Cli {
    /// Override the repository root supplied by the launcher.
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(clap::Subcommand)]
enum Command {
    /// Build the original lantern as portable glTF, entirely in Rust.
    Lantern(lantern::Args),
    /// Make the shapes of the lobby table's things from their layers.
    LobbyTable(table::Args),
    /// Stamp the documentation's drawn pictures, dark and light, from their sources.
    Diagrams(diagrams::Args),
}

/// Execute art tools from any working directory using the launcher's root.
///
/// # Errors
/// Returns an error for invalid arguments, failed parity checks, or I/O.
pub fn run(root: &Path, args: &[String]) -> Result<()> {
    let cli =
        match Cli::try_parse_from(std::iter::once("art").chain(args.iter().map(String::as_str))) {
            Ok(cli) => cli,
            Err(error)
                if matches!(
                    error.kind(),
                    clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
                ) =>
            {
                error.print()?;
                return Ok(());
            }
            Err(error) => return Err(error.into()),
        };
    let root = cli.root.as_deref().unwrap_or(root);
    match cli.command {
        Command::Lantern(options) => lantern::run(root, &options),
        Command::LobbyTable(options) => table::run(root, &options),
        Command::Diagrams(options) => diagrams::run(root, &options),
    }
}

// Same-directory temporary files make publishing atomic per file, without a
// Python helper or a runtime tempfile dependency. IDs follow the workspace v7 rule.
fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;
    let temporary = parent.join(format!(".baylee-art-{}.tmp", uuid::Uuid::now_v7()));
    let outcome = (|| {
        use std::io::Write as _;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        std::fs::rename(&temporary, path).with_context(|| format!("publish {}", path.display()))
    })();
    if outcome.is_err() {
        let _ = std::fs::remove_file(temporary);
    }
    outcome
}
