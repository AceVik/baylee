//! Opt-in release Mac task. launchd runs the installed binary periodically.
//! Only a published, annotated release on main can reach the signer.
mod emulator;
mod follow;
mod releases;
mod tag;

pub use follow::Follow;
pub(super) use follow::password;

use anyhow::{Result, ensure};
use std::process::{Command, Stdio};

const REPO: &str = "AceVik/baylee";
const SERIAL: &str = "emulator-5580";

fn capture(command: &mut Command) -> Result<String> {
    let out = command.stderr(Stdio::inherit()).output()?;
    ensure!(
        out.status.success(),
        "failed: {}",
        command.get_program().to_string_lossy()
    );
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

fn run(command: &mut Command) -> Result<()> {
    ensure!(
        command.status()?.success(),
        "failed: {}",
        command.get_program().to_string_lossy()
    );
    Ok(())
}

fn git(args: &[&str]) -> Result<String> {
    capture(Command::new("git").args(args))
}
