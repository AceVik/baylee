//! The one Rust version the gates and CI share. `rust-toolchain.toml` pins it
//! and rustup follows that file, but `RUSTUP_TOOLCHAIN`, `cargo +version` and
//! `RUSTC` beat it, and a gate run by another compiler says nothing about CI:
//! 1.101.0 brought lints that turned `main` red on 24.12.2026 while the gates,
//! still on 1.100, were green. So a gate names its compiler and refuses any
//! other ([`require_pinned`]), and a test here holds every workflow to the
//! same version.
use crate::run;
use anyhow::{Context, Result, ensure};
use std::fs;

const FILE: &str = "rust-toolchain.toml";

/// Says which rustc the gate runs with, and refuses one that is not the
/// pinned one. Asked in the checkout's root, as cargo asks: `RUSTC` where it
/// is set, otherwise the `rustc` on `PATH`, which is rustup's.
pub fn require_pinned() -> Result<()> {
    let pinned = pinned(&fs::read_to_string(FILE).with_context(|| format!("reading {FILE}"))?)?;
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let said = [
        ("rustc", asked(&mut run::command(&rustc, ["-vV"]))?),
        ("cargo", asked(&mut run::cargo_with(["-vV"]))?),
    ];
    for (tool, version) in &said {
        refuse_other(tool, version, &pinned)?;
    }
    println!(
        "gate: {} (pinned in {FILE})",
        said[0].1.lines().next().unwrap_or_default()
    );
    Ok(())
}

fn asked(command: &mut std::process::Command) -> Result<String> {
    let shown = format!("{command:?}");
    let output = command
        .output()
        .with_context(|| format!("running {shown}"))?;
    ensure!(
        output.status.success(),
        "{shown} failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Compares the `release:` line of `rustc -vV` or `cargo -vV` with the pin.
fn refuse_other(tool: &str, version: &str, pinned: &str) -> Result<()> {
    let release = version
        .lines()
        .find_map(|line| line.strip_prefix("release: "))
        .with_context(|| format!("`{tool} -vV` names no release"))?
        .trim();
    ensure!(
        release == pinned,
        "this runs with {tool} {release}, but {FILE} pins {pinned} and CI uses that one, so \
         this gate would prove nothing. Unset RUSTUP_TOOLCHAIN and RUSTC, leave out \
         `cargo +version`, and run it again"
    );
    Ok(())
}

/// The version `rust-toolchain.toml` pins: a whole one, because a channel
/// (`stable`) or `1.101` moves without a commit.
fn pinned(file: &str) -> Result<String> {
    let channel = file
        .lines()
        .find_map(|line| line.strip_prefix("channel = \"")?.strip_suffix('"'))
        .with_context(|| format!("{FILE} names no channel"))?;
    let parts: Vec<&str> = channel.split('.').collect();
    ensure!(
        parts.len() == 3 && parts.iter().all(|part| part.parse::<u16>().is_ok()),
        "{FILE} has to pin a whole version such as 1.101.0, not `{channel}`"
    );
    Ok(channel.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn a_pin_is_a_whole_version() {
        let file = |channel: &str| format!("[toolchain]\nchannel = \"{channel}\"\n");
        assert_eq!(pinned(&file("1.101.0")).unwrap(), "1.101.0");
        for moving in ["stable", "1.101", "nightly-2026-12-24"] {
            let refused = pinned(&file(moving)).unwrap_err().to_string();
            assert!(refused.contains(moving), "{refused}");
        }
        assert!(pinned("[toolchain]\n").is_err());
    }

    #[test]
    fn another_compiler_is_refused_by_name() {
        let said = "rustc 1.100.1 (20ddd0171 2026-11-25)\nbinary: rustc\nrelease: 1.100.1\n";
        refuse_other("rustc", said, "1.100.1").unwrap();
        let refused = refuse_other("rustc", said, "1.101.0")
            .unwrap_err()
            .to_string();
        assert!(
            refused.contains("rustc 1.100.1") && refused.contains("pins 1.101.0"),
            "{refused}"
        );
        assert!(refuse_other("rustc", "rustc 1.101.0\n", "1.101.0").is_err());
    }

    /// Where a checkout keeps its workflows and actions, as `(name, text)`.
    fn workflows(root: &Path) -> Vec<(String, String)> {
        let github = root.join(".github");
        let mut files: Vec<_> = fs::read_dir(github.join("workflows"))
            .unwrap()
            .chain(fs::read_dir(github.join("actions")).unwrap())
            .map(|entry| entry.unwrap().path())
            .map(|path| {
                if path.is_dir() {
                    path.join("action.yml")
                } else {
                    path
                }
            })
            .collect();
        files.sort();
        files
            .into_iter()
            .map(|path| {
                let name = path.strip_prefix(&github).unwrap().display().to_string();
                (name, fs::read_to_string(&path).unwrap())
            })
            .collect()
    }

    /// The step a line belongs to: from its `- ` to the next line indented no
    /// deeper than that dash.
    fn step<'a>(lines: &[&'a str], at: usize) -> Vec<&'a str> {
        let indent = |line: &str| line.len() - line.trim_start().len();
        let start = (0..=at)
            .rev()
            .find(|&i| lines[i].trim_start().starts_with("- "))
            .expect("a step starts with a dash");
        let end = (start + 1..lines.len())
            .find(|&i| !lines[i].trim().is_empty() && indent(lines[i]) <= indent(lines[start]))
            .unwrap_or(lines.len());
        lines[start..end].to_vec()
    }

    /// Every workflow and action installs the version `rust-toolchain.toml`
    /// pins. An install that names none gets the action's own default, the
    /// newest stable, with the job's components and targets added to that one
    /// and the cache keyed by it, while cargo follows the file. Nothing names
    /// another toolchain by hand either, the job that sorts the changed paths
    /// included: its classifier is a crate of this workspace.
    #[test]
    fn every_workflow_installs_the_pinned_toolchain() {
        let pinned = pinned(&fs::read_to_string(root().join(FILE)).unwrap()).unwrap();
        let mut installs = 0;
        for (file, text) in workflows(&root()) {
            let lines: Vec<&str> = text.lines().collect();
            for (at, line) in lines.iter().enumerate() {
                let line = line.trim();
                if line.starts_with('#') {
                    continue;
                }
                let place = format!("{file}:{}: {line}", at + 1);
                if line.contains("uses: dtolnay/rust-toolchain@") {
                    installs += 1;
                    assert!(
                        step(&lines, at)
                            .iter()
                            .any(|line| line.trim_start().starts_with("toolchain: ")),
                        "{place} names no version, so it would install the newest stable; \
                         {FILE} pins {pinned}"
                    );
                }
                if let Some(version) = line.strip_prefix("toolchain: ") {
                    assert_eq!(version.trim_matches(['"', '\'']), pinned, "{place}");
                }
                for other in [
                    "RUSTUP_TOOLCHAIN",
                    "rustup toolchain",
                    "rustup default",
                    "rustup update",
                    "rustup override",
                    "cargo +",
                    "rustc +",
                ] {
                    assert!(
                        !line.contains(other),
                        "{place} chooses a toolchain by hand; {FILE} pins {pinned}"
                    );
                }
            }
        }
        assert!(installs > 20, "only {installs} installs were read");
    }

    /// The job every other waits for ends when its classifier fails. While its
    /// answer was read through a process substitution, a compiler one version
    /// too old left every answer empty and a version commit's run went green
    /// with every job skipped (31.12.2026).
    #[test]
    fn a_failed_classifier_ends_the_run() {
        let ci = fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
        let (_, job) = ci.split_once("\n  changes:\n").unwrap();
        let (job, _) = job.split_once("\n  fmt:\n").unwrap();
        assert!(job.contains("shell: bash\n"), "`bash -eo pipefail`: {job}");
        assert!(job.contains("classes=$(cargo dev ci-changes <<<\"$files\")\n"));
        assert!(!job.contains("< <(cargo"), "{job}");
        assert!(job.contains(": \"${code:?}\" \"${docs:?}\" \"${web:?}\" \"${ci:?}\"\n"));
    }

    /// Baylee always builds with the newest Rust, so the minimum in
    /// `Cargo.toml` is the pinned version and no older one is promised.
    #[test]
    fn the_declared_minimum_is_the_pinned_version() {
        let pinned = pinned(&fs::read_to_string(root().join(FILE)).unwrap()).unwrap();
        let manifest = fs::read_to_string(root().join("Cargo.toml")).unwrap();
        let declared = manifest
            .lines()
            .find_map(|line| line.strip_prefix("rust-version = "))
            .expect("Cargo.toml declares a rust-version")
            .trim_matches('"');
        let minor = pinned.rsplit_once('.').unwrap().0;
        assert_eq!(declared, minor, "rust-version in Cargo.toml");
    }
}
