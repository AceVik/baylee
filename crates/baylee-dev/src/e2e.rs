//! `cargo dev e2e`: the client's end-to-end tests (`docs/dev/e2e.md`).
//!
//! Builds `baylee-client` with `dev-control` once, copies it into the run's
//! own directory (a later build in a shared target would replace the binary
//! under a running test), then runs `baylee-client-e2e`'s ignored tests
//! against that copy. Each test starts, drives and closes its own client;
//! afterwards no process of the copy may be left, and one that is gets
//! killed and fails the run.
use crate::run::{cargo_with, code, command, status};
use anyhow::{Context, Result, bail};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Stdio,
    time::{SystemTime, UNIX_EPOCH},
};

/// What `cargo dev e2e` was asked.
#[derive(clap::Args)]
pub struct E2e {
    /// Clients open at once (`BAYLEE_E2E_JOBS`).
    #[arg(long, default_value_t = 1)]
    pub jobs: usize,
    /// The screen they open on: `builtin`, `primary`, `default` or an index
    /// (default: the built-in display on macOS; `BAYLEE_E2E_MONITOR`).
    #[arg(long)]
    pub monitor: Option<String>,
    /// Test the client the last build left in `target/debug`, without
    /// building it.
    #[arg(long)]
    pub no_build: bool,
    /// Only the tests whose names contain one of these.
    pub filters: Vec<String>,
}

/// The client with its harness and the engine beside it, in one build.
///
/// The bare feature: cargo enables it on each selected package that declares
/// it. `baylee-client/dev-control` does not reach the binary: `baylee-client`
/// is also its own dev-dependency (for `embedded-host`), and cargo takes the
/// slash as that dependency's feature, so the client built without the
/// harness and every test waited on a port nobody opened (30.11.–03.12.2026).
/// `baylee-pgo` builds its training client the same way. The table half
/// (`baylee-client-table`) is not named: `baylee-client`'s `dev-control`
/// forwards to it, and the table has the same self-dev-dependency, so its
/// `dev-control` arrives only through that forward, never through a `-p`.
pub(crate) const BUILD: [&str; 10] = [
    "build",
    "-p",
    "baylee-client",
    "-p",
    "baylee-engine-local",
    "-p",
    "baylee-party",
    "--features",
    "dev-control",
    "--message-format=json-render-diagnostics",
];

/// Runs the suite; the exit code is the tests'.
pub fn run(options: &E2e) -> Result<i32> {
    if !options.no_build {
        build()?;
    }
    let name = format!(
        "run-{}",
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs()
    );
    let dir = PathBuf::from("target/e2e").join(&name);
    let binary = copy_client(&dir, &name)?;
    println!(
        "e2e: client {} — artifacts in {}",
        binary.display(),
        dir.display()
    );
    // Every test file runs even when an earlier one failed: one run reports
    // every red.
    let mut tests = cargo_with([
        "test",
        "-p",
        "baylee-client-e2e",
        "--tests",
        "--no-fail-fast",
        "--",
    ]);
    tests
        .arg("--ignored")
        .arg(format!("--test-threads={}", options.jobs.max(1)))
        .args(&options.filters)
        .env("BAYLEE_E2E_CLIENT", &binary)
        .env("BAYLEE_E2E_RUN", &name)
        .env("BAYLEE_E2E_JOBS", options.jobs.max(1).to_string());
    if let Some(monitor) = &options.monitor {
        tests.env("BAYLEE_E2E_MONITOR", monitor);
    }
    let result = code(status(&mut tests));
    let left = leftovers(&binary);
    if !left.is_empty() {
        // Close what a crashed test could not, then say so: a client left
        // open is a defect of the run even when every test passed.
        end(&left);
        bail!(
            "client process(es) {} outlived their tests and were killed",
            left.join(", ")
        );
    }
    Ok(result)
}

/// Builds the client and the engine, and proves cargo built the client's
/// binary with the harness: its own report of the artifact names the
/// features, which a misspelt flag would otherwise leave out silently.
fn build() -> Result<()> {
    let output = cargo_with(BUILD)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .output()
        .context("running cargo build")?;
    if !output.status.success() {
        bail!("the dev-control client did not build");
    }
    client_features(&String::from_utf8_lossy(&output.stdout))?
        .contains(&"dev-control".to_owned())
        .then_some(())
        .context("cargo built baylee-client without its dev-control harness")
}

/// The features cargo built the `baylee-client` binary with, from its
/// `--message-format=json` lines.
fn client_features(messages: &str) -> Result<Vec<String>> {
    messages
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|m| {
            m["reason"] == "compiler-artifact"
                && m["target"]["name"] == "baylee-client"
                && m["target"]["kind"]
                    .as_array()
                    .is_some_and(|kinds| kinds.iter().any(|k| k == "bin"))
        })
        .context("cargo reported no baylee-client binary")?["features"]
        .as_array()
        .context("cargo's artifact report has no features")?
        .iter()
        .map(|f| {
            f.as_str()
                .map(str::to_owned)
                .context("a feature that is not a string")
        })
        .collect()
}

/// Copies the built client into the run's `bin` as `baylee-client-<run>`, a
/// name no other program has: on Windows a process is found by its image
/// name, and a player's own `baylee-client.exe` must never be taken for a
/// test's. The engine keeps its name, which the client looks for beside it.
fn copy_client(dir: &Path, run: &str) -> Result<PathBuf> {
    let debug = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| PathBuf::from("target"), PathBuf::from)
        .join("debug");
    let built = debug
        .join("baylee-client")
        .with_extension(std::env::consts::EXE_EXTENSION);
    let bin = dir.join("bin");
    fs::create_dir_all(&bin)?;
    let copy = bin
        .join(format!("baylee-client-{run}"))
        .with_extension(std::env::consts::EXE_EXTENSION);
    fs::copy(&built, &copy).with_context(|| {
        format!(
            "no client at {}: build it with `cargo build -p baylee-client --features dev-control`",
            built.display()
        )
    })?;
    for name in ["baylee-engine-local", "baylee-party"] {
        let program = format!("{name}{}", std::env::consts::EXE_SUFFIX);
        fs::copy(debug.join(&program), bin.join(&program))
            .with_context(|| format!("staging {name} beside the e2e client"))?;
    }
    copy.canonicalize().context("the copied client")
}

/// The ids of every process still running the copied binary.
#[cfg(unix)]
fn leftovers(binary: &Path) -> Vec<String> {
    let Ok(out) = command("pgrep", ["-f"]).arg(binary).output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

/// The ids of every process still running the copied binary, by its image
/// name, which [`copy_client`] made the run's own. Windows has no `pgrep`:
/// before this the check found nothing there and passed every run.
#[cfg(windows)]
fn leftovers(binary: &Path) -> Vec<String> {
    let Some(image) = binary.file_name().and_then(|n| n.to_str()) else {
        return Vec::new();
    };
    let Ok(out) = command(
        "tasklist",
        ["/FO", "CSV", "/NH", "/FI", &format!("IMAGENAME eq {image}")],
    )
    .output() else {
        return Vec::new();
    };
    tasks_named(&String::from_utf8_lossy(&out.stdout), image)
}

/// The process ids `tasklist /FO CSV /NH` lists for `image`: one quoted row
/// per process, image name first and id second. Its line for no match is
/// prose in the system's language, which matches no image name.
#[cfg_attr(not(windows), allow(dead_code))]
fn tasks_named(csv: &str, image: &str) -> Vec<String> {
    csv.lines()
        .filter_map(|row| {
            let mut fields = row.trim().split("\",\"");
            let name = fields.next()?.strip_prefix('"')?;
            let pid = fields.next()?;
            (name.eq_ignore_ascii_case(image) && pid.chars().all(|c| c.is_ascii_digit()))
                .then(|| pid.to_owned())
        })
        .collect()
}

/// Ends the processes [`leftovers`] found.
fn end(pids: &[String]) {
    if cfg!(windows) {
        for pid in pids {
            let _ = status(&mut command("taskkill", ["/F", "/PID", pid]));
        }
    } else {
        let _ = status(&mut command("kill", pids));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two of cargo's lines as `cargo build --message-format=json` writes
    /// them for the client, trimmed to the fields read.
    fn artifacts(features: &str) -> String {
        format!(
            "{{\"reason\":\"compiler-artifact\",\"target\":{{\"kind\":[\"lib\"],\"name\":\"baylee_client\"}},\"features\":[]}}\n\
             {{\"reason\":\"compiler-artifact\",\"target\":{{\"kind\":[\"bin\"],\"name\":\"baylee-client\"}},\"features\":[{features}],\"fresh\":true}}\n\
             {{\"reason\":\"build-finished\",\"success\":true}}"
        )
    }

    #[test]
    fn stages_the_three_programs_from_cargos_target_directory() -> Result<()> {
        const CHILD: &str = "BAYLEE_TEST_STAGE";
        if let Some(target) = std::env::var_os(CHILD) {
            let copy = copy_client(&PathBuf::from(target).join("run"), "test")?;
            assert_eq!(fs::read(copy)?, b"baylee-client");
            return Ok(());
        }
        let root = tempfile::tempdir()?;
        let target = root.path().join("elsewhere");
        let debug = target.join("debug");
        fs::create_dir_all(&debug)?;
        for name in ["baylee-client", "baylee-engine-local", "baylee-party"] {
            fs::write(
                debug.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)),
                name,
            )?;
        }
        assert!(
            std::process::Command::new(std::env::current_exe()?)
                .current_dir(root.path())
                .env(CHILD, &target)
                .env("CARGO_TARGET_DIR", &target)
                .arg("stages_the_three_programs")
                .status()?
                .success()
        );
        Ok(())
    }

    #[test]
    fn the_build_reads_the_features_of_the_client_binary() -> Result<()> {
        assert_eq!(
            client_features(&artifacts("\"dev-control\""))?,
            ["dev-control"]
        );
        // The binary built without the harness, as `baylee-client/dev-control`
        // left it: no features, which the build refuses.
        assert!(client_features(&artifacts(""))?.is_empty());
        assert!(client_features("{\"reason\":\"build-finished\"}").is_err());
        Ok(())
    }

    #[test]
    fn a_left_client_is_found_by_its_image_name_in_the_task_list() {
        let image = "baylee-client-run-1796256000.exe";
        let csv = "\"baylee-client-run-1796256000.exe\",\"4120\",\"Console\",\"1\",\"712.448 K\"\r\n\
                   \"BAYLEE-CLIENT-RUN-1796256000.EXE\",\"5532\",\"Console\",\"1\",\"80.004 K\"\r\n";
        assert_eq!(tasks_named(csv, image), ["4120", "5532"]);
        // A player's own client has another name; no match is prose.
        let other = "\"baylee-client.exe\",\"900\",\"Console\",\"1\",\"700.000 K\"\r\n";
        assert!(tasks_named(other, image).is_empty());
        let none = "INFORMATION: Es werden keine Aufgaben mit den angegebenen Kriterien ausgef\u{fc}hrt.\r\n";
        assert!(tasks_named(none, image).is_empty());
    }
}
