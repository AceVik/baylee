//! The documentation check (`cargo tools docs`, `docs/dev-tools.md`
//! §"Documentation"): every page and section that a document or a comment
//! names exists. The gate's `docs` step and CI's `fmt` job run it.
//!
//! The tool is a workspace of its own (its `Cargo.toml` says why), so no
//! `--workspace` run builds or tests it: the gate's `docs-tests` step does.
use crate::run::cargo_with;
use std::process::Command;

/// The tool's manifest, a workspace of its own.
const MANIFEST: &str = "tools/docs-check/Cargo.toml";

/// `cargo <verb> --release --locked --manifest-path tools/docs-check/Cargo.toml`:
/// optimised, because it reads fifty thousand files.
fn cargo(verb: &str) -> Command {
    let mut command = cargo_with([
        verb,
        "--quiet",
        "--release",
        "--locked",
        "--manifest-path",
        MANIFEST,
    ]);
    // The same as `cargo tools docs` uses.
    command.env("CARGO_TARGET_DIR", "target/docs-check");
    command
}

/// The check of this checkout. Strict: a list of known faults that is missing,
/// or cannot be compared with the one where the branch left `origin/main`,
/// fails it.
pub fn check() -> Command {
    let mut command = cargo("run");
    command.args(["--", ".", "check", "--strict"]);
    command
}

/// The tool's own tests.
pub fn tests() -> Command {
    cargo("test")
}
