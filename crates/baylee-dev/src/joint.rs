//! `cargo dev joint`: the self-updating gateway tried with the real programs
//! (`docs/releasing.md` §"The joint test"). Linux only.
//!
//! It builds two versions of the server's programs from one commit, the
//! second differing only in its version and therefore in its build identity,
//! and runs `baylee-gateway`'s ignored `e2e_joint::` scenarios against them.
//! The scenarios sign the packages with a key made for the run and serve them
//! on loopback; only a gateway built with `test-packages` believes either.

use crate::fixture::Postgres;
use crate::run::{cargo, command};
use anyhow::{Context, Result, bail, ensure};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The two versions packed. Both are pre-releases later than the release
/// they are built from, so a gateway of the first is offered the second.
const VERSIONS: [&str; 2] = ["0.6.0-t1", "0.6.0-t2"];
/// The release a running gateway comes from: 0.5.4.
const OLD: &str = "3c93ac40bf";
const PROFILE: &str = "ci-release";

#[derive(clap::Args, Debug)]
pub struct Joint {
    /// Where the builds and the scenarios' folders go. Keep it short: a
    /// socket's path is made under it.
    #[arg(long)]
    work: Option<PathBuf>,
    /// Scenarios run at once.
    #[arg(long, default_value_t = 3)]
    threads: u32,
    /// Keep the packages already built, though `HEAD` has moved: for work on
    /// the scenarios alone.
    #[arg(long)]
    reuse: bool,
    /// Only the scenarios whose name holds this.
    #[arg(default_value = "")]
    only: String,
}

pub fn run(joint: &Joint) -> i32 {
    match attempt(joint) {
        Ok(()) => 0,
        Err(why) => {
            eprintln!("joint: {why:#}");
            1
        }
    }
}

fn done(command: &mut Command, what: &str) -> Result<()> {
    let status = command.status().with_context(|| what.to_owned())?;
    ensure!(status.success(), "{what} failed ({status})");
    Ok(())
}

fn said(command: &mut Command, what: &str) -> Result<String> {
    let out = command.output().with_context(|| what.to_owned())?;
    ensure!(out.status.success(), "{what} failed ({})", out.status);
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn attempt(joint: &Joint) -> Result<()> {
    ensure!(
        cfg!(target_os = "linux"),
        "the joint test reads /proc and needs a Linux machine"
    );
    let root = std::env::current_dir()?;
    let work = joint
        .work
        .clone()
        .unwrap_or_else(|| root.join("target/joint"));
    fs::create_dir_all(work.join("p"))?;
    let target =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
    let commit = said(&mut command("git", ["rev-parse", "HEAD"]), "git rev-parse")?;
    let changed = said(
        &mut command("git", ["status", "--porcelain", "--untracked-files=no"]),
        "git status",
    )?;
    ensure!(
        changed.is_empty(),
        "commit first: the packages are built from HEAD, the scenarios from the tree"
    );
    for version in VERSIONS {
        let kept = work.join("p").join(version).join("from");
        if joint.reuse && kept.is_file() {
            println!("joint: {version} is kept as it was built (--reuse)");
        } else {
            package(&root, &work, &target, &commit, version)?;
        }
    }

    let old = work.join("p/old");
    if joint.reuse && old.join("from").is_file() {
        println!("joint: the old release is kept as it was built (--reuse)");
    } else {
        released(&root, &work, &target, &old)?;
    }

    let postgres = Postgres::start("baylee-joint", "1g", 1 << 30)?;
    let tested = scenarios(joint, &work, &postgres);
    let ended = postgres.finish();
    let left = leftovers(&work.join("r"));
    for (id, program) in &left {
        eprintln!("joint: left running: {id} {program}");
        let _ = command("kill", ["-KILL", id.as_str()]).status();
    }
    tested?;
    ended?;
    ensure!(left.is_empty(), "the scenarios left processes behind");
    Ok(())
}

fn scenarios(joint: &Joint, work: &Path, postgres: &Postgres) -> Result<()> {
    let filter = format!("e2e_joint::scenarios::{}", joint.only);
    let threads = format!("--test-threads={}", joint.threads);
    done(
        cargo()
            .args(["test", "--locked", "--profile", PROFILE])
            .args(["-p", "baylee-gateway", "--features", "test-packages"])
            .args(["--test", "e2e", "--", "--ignored", "--nocapture"])
            .args([threads.as_str(), filter.as_str()])
            .env("BAYLEE_JOINT", work)
            .env("DATABASE_URL", postgres.admin_url())
            .env_remove("BAYLEE_BUILD_STAMP"),
        "the scenarios",
    )
}

/// The programs of `version` under `work/p/<version>`, built from `commit`
/// with nothing changed but the workspace's version.
fn package(root: &Path, work: &Path, target: &Path, commit: &str, version: &str) -> Result<()> {
    let out = work.join("p").join(version);
    if fs::read_to_string(out.join("from")).is_ok_and(|from| from == commit) {
        println!("joint: {version} of {commit} is built already");
        return Ok(());
    }
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out)?;
    let source = checked_out(root, work, commit)?;
    let git = |args: &[&str]| {
        let mut git = command("git", ["-C"]);
        git.arg(&source)
            .args(["-c", "user.name=joint", "-c", "user.email=joint@invalid"])
            .args(args);
        git
    };
    let manifest = source.join("Cargo.toml");
    let text = fs::read_to_string(&manifest)?;
    fs::write(&manifest, with_version(&text, version)?)?;
    let build = || {
        let mut build = cargo();
        build
            .current_dir(&source)
            .env("CARGO_TARGET_DIR", target)
            .env_remove("BAYLEE_BUILD_STAMP");
        build
    };
    done(
        build().args(["update", "--workspace", "--offline", "--quiet"]),
        "cargo update --workspace",
    )?;
    done(
        &mut git(&["commit", "--quiet", "--all", "-m", version]),
        "git commit",
    )?;
    let built = target.join(PROFILE);
    let engine = |features: &[&str], name: &str| -> Result<()> {
        done(
            build()
                .args(["build", "--profile", PROFILE])
                .args([
                    "-p",
                    "baylee-engine-server",
                    "--bin",
                    "baylee-engine-server",
                ])
                .args(features),
            "building an engine",
        )?;
        fs::copy(built.join("baylee-engine-server"), out.join(name))?;
        Ok(())
    };
    // The two builds a gateway names when one is missing: with the loop rule,
    // the crate's default, and without it.
    engine(&[], "baylee-engine-standard-loops")?;
    engine(&["--no-default-features"], "baylee-engine-server")?;
    done(
        build()
            .args(["build", "--profile", PROFILE, "--workspace"])
            .args(["--bin", "baylee-gateway", "--bin", "baylee-agent"])
            .args(["--features", "baylee-gateway/test-packages"]),
        "building the gateway and the agent",
    )?;
    done(
        build().args(["build", "--profile", PROFILE]).args([
            "-p",
            "baylee-companions",
            "--example",
            "fake-part",
        ]),
        "building the stand-in",
    )?;
    for name in ["baylee-gateway", "baylee-agent"] {
        fs::copy(built.join(name), out.join(name))?;
    }
    fs::copy(built.join("examples/fake-part"), out.join("fake-part"))?;
    let stamped = said(
        &mut command(
            "git",
            ["-C", &source.to_string_lossy(), "rev-parse", "HEAD"],
        ),
        "git rev-parse",
    )?;
    fs::write(out.join("commit"), &stamped)?;
    for (program, argument) in [
        ("baylee-agent", "--metadata"),
        ("baylee-engine-server", "--metadata"),
        ("baylee-engine-standard-loops", "--metadata"),
    ] {
        let identity = said(
            command(out.join(program).to_str().unwrap_or(program), [argument]).env_clear(),
            program,
        )?;
        println!("joint: {version} {program}: {identity}");
        ensure!(
            identity.contains(version),
            "{program} does not say it is {version}"
        );
    }
    fs::write(out.join("from"), commit)?;
    Ok(())
}

/// The server's programs of the release before, as it was tagged.
fn released(root: &Path, work: &Path, target: &Path, out: &Path) -> Result<()> {
    if fs::read_to_string(out.join("from")).is_ok_and(|from| from == OLD) {
        println!("joint: the release {OLD} is built already");
        return Ok(());
    }
    let _ = fs::remove_dir_all(out);
    fs::create_dir_all(out)?;
    let source = checked_out(root, work, OLD)?;
    // A target of its own: the release has the version of the tree it is
    // tried against, and cargo would take one's build for the other's.
    let target = target.join("joint-old");
    let built = target.join(PROFILE);
    let build = |args: &[&str]| {
        done(
            cargo()
                .current_dir(&source)
                .env("CARGO_TARGET_DIR", &target)
                .env_remove("BAYLEE_BUILD_STAMP")
                .args(["build", "--locked", "--profile", PROFILE])
                .args(args),
            "building the old release",
        )
    };
    let engine = [
        "-p",
        "baylee-engine-server",
        "--bin",
        "baylee-engine-server",
    ];
    build(&engine)?;
    fs::copy(
        built.join("baylee-engine-server"),
        out.join("baylee-engine-standard-loops"),
    )?;
    build(&[&engine[..], &["--no-default-features"]].concat())?;
    fs::copy(
        built.join("baylee-engine-server"),
        out.join("baylee-engine-server"),
    )?;
    build(&[
        "--workspace",
        "--bin",
        "baylee-gateway",
        "--bin",
        "baylee-agent",
    ])?;
    for name in ["baylee-gateway", "baylee-agent"] {
        fs::copy(built.join(name), out.join(name))?;
    }
    let manifest = fs::read_to_string(source.join("Cargo.toml"))?;
    let version = manifest
        .lines()
        .find_map(|line| line.strip_prefix("version = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .context("the old release's version")?;
    fs::write(out.join("version"), version)?;
    fs::write(out.join("from"), OLD)?;
    Ok(())
}

/// The scratch checkout the programs are built in, at `commit`.
fn checked_out(root: &Path, work: &Path, commit: &str) -> Result<PathBuf> {
    let source = work.join("src");
    if !source.join(".git").is_dir() {
        done(
            command("git", ["clone", "--quiet", "--shared", "--no-checkout"])
                .arg(root)
                .arg(&source),
            "git clone",
        )?;
    }
    done(
        command("git", ["-C"])
            .arg(&source)
            .args(["checkout", "--quiet", "--force", commit]),
        "git checkout",
    )?;
    Ok(source)
}

/// `Cargo.toml` with the workspace's version replaced.
fn with_version(manifest: &str, version: &str) -> Result<String> {
    let mut within = false;
    let mut done = 0;
    let mut out = String::new();
    for line in manifest.lines() {
        if line.starts_with('[') {
            within = line == "[workspace.package]";
        }
        if within && line.starts_with("version = ") {
            let _ = writeln!(out, "version = \"{version}\"");
            done += 1;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if done != 1 {
        bail!("Cargo.toml has no one workspace version");
    }
    Ok(out)
}

/// Processes whose program lies under `dir`.
fn leftovers(dir: &Path) -> Vec<(String, String)> {
    let Ok(all) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    all.flatten()
        .filter_map(|entry| {
            let program = fs::read_link(entry.path().join("exe")).ok()?;
            program.starts_with(dir).then(|| {
                (
                    entry.file_name().to_string_lossy().into_owned(),
                    program.display().to_string(),
                )
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_workspaces_version_is_replaced() {
        let manifest = "[workspace.package]\nversion = \"1.0.0\"\n[x]\nversion = \"2\"\n";
        assert_eq!(
            with_version(manifest, "1.0.1-t1").unwrap(),
            "[workspace.package]\nversion = \"1.0.1-t1\"\n[x]\nversion = \"2\"\n"
        );
        assert!(with_version("[x]\n", "1").is_err());
    }
}
