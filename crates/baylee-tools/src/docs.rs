//! `cargo tools docs`: the documentation check, which is Baylee Central's
//! (`tools/docs-check`, and why it is started and not linked).

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};

/// Runs the check with these arguments and ends with its exit code.
///
/// # Errors
/// Returns an error when cargo cannot be started.
pub fn run(root: &Path, args: &[String]) -> Result<()> {
    let status = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(["run", "--quiet", "--release", "--locked", "--manifest-path"])
        .arg(root.join("tools/docs-check/Cargo.toml"))
        .arg("--")
        .arg(root)
        .args(args)
        // The same as the gate's step uses (`baylee-dev`, `docs.rs`).
        .env("CARGO_TARGET_DIR", root.join("target/docs-check"))
        .status()
        .context("cargo could not be started")?;
    if !status.success() {
        // What is wrong has been said.
        std::process::exit(status.code().unwrap_or(1));
    }
    Ok(())
}
