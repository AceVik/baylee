//! The LAN party reached over a real network (`baylee-party`'s
//! `tests/party/network.rs`, Linux only).
//!
//! Those tests give this computer network cards and addresses. So each runs in a
//! network namespace of its own, which ends with it, and never in a normal test
//! run. An unprivileged user namespace is enough where the system allows one;
//! `sudo` is used only when it is asked for.
use crate::run::{self, cargo_with};
use anyhow::{Context, Result, bail};
use std::path::PathBuf;
use std::process::{Command, Stdio};

const TESTS: [&str; 2] = ["network::a_crowd", "network::one_network"];

pub fn run(sudo: bool) -> Result<i32> {
    if !cfg!(target_os = "linux") {
        bail!("network namespaces are Linux's");
    }
    let way: &[&str] = if sudo {
        &["sudo", "-n", "unshare", "--mount", "--net"]
    } else {
        &["unshare", "--user", "--map-root-user", "--mount", "--net"]
    };
    let alone = || {
        let mut command = Command::new(way[0]);
        command.args(&way[1..]).stdin(Stdio::null());
        command
    };
    if !run::succeeds(alone().arg("true")) {
        let instead = if sudo {
            "sudo asks for a password here"
        } else {
            "this system gives no network namespace to everybody; --sudo makes one as root"
        };
        bail!("{instead}");
    }
    let program = built()?;
    let mut steps = run::Steps::default();
    for test in TESTS {
        // Its own words are the proof that it ran: a name that matches nothing
        // ends well too.
        let ran = run::captured(alone().arg(&program).args([
            test,
            "--exact",
            "--ignored",
            "--nocapture",
        ]));
        let ran = ran.context("starting the test")?;
        let said = run::text(&ran);
        let passed = ran.status.success() && said.contains("1 passed");
        if !passed {
            println!("{said}");
        }
        println!("{} {test}", if passed { "ok  " } else { "FAIL" });
        steps.record(passed);
    }
    Ok(steps.finish())
}

/// Builds the tests as whoever asked, and says where they are.
fn built() -> Result<PathBuf> {
    let build = ["test", "--locked", "-p", "baylee-party", "--test", "party"];
    let mut command = cargo_with(build);
    command
        .args(["--no-run", "--message-format=json"])
        .stderr(Stdio::inherit());
    let built = command.output().context("starting cargo")?;
    if !built.status.success() {
        bail!("the tests do not build");
    }
    String::from_utf8_lossy(&built.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|one| one["target"]["name"] == "party")
        .find_map(|one| one["executable"].as_str().map(PathBuf::from))
        .context("cargo named no test program")
}
