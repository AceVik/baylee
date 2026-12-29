//! Fail-closed CI run policy, with an injectable JSON API for offline tests.
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{env, process::Command};

/// The desktop packages a release ships, each with its archive's extension.
/// Intel Macs had a sixth from 0.1.0 to 0.4.3 (owner, 19.12.2026;
/// `docs/releasing.md` §"No Intel Mac package").
pub(super) const TARGETS: [(&str, &str); 5] = [
    ("x86_64-unknown-linux-gnu", "tar.gz"),
    ("aarch64-unknown-linux-gnu", "tar.gz"),
    ("x86_64-pc-windows-msvc", "zip"),
    ("aarch64-pc-windows-msvc", "zip"),
    ("aarch64-apple-darwin", "zip"),
];
/// The jobs a release's CI run must have run and passed, each by its exact
/// name. The test suites run one job per package group (`cargo dev
/// ci-groups`, `ci.yml`'s two `group:` matrices), and every row is named
/// here: a prefix would pass a run that lost a group, since a job that never
/// started is no job the run lists. `tests.rs` pins this list to the
/// workflow's matrices.
pub(super) const REQUIRED_JOBS: [&str; 19] = [
    "fmt",
    "clippy",
    "test (cards)",
    "test (rules)",
    "test (host)",
    "test (client)",
    "test (servers)",
    "test-release (cards)",
    "test-release (rules)",
    "test-release (host)",
    "test-release (client)",
    "test-release (servers)",
    "shipped-features",
    "validate",
    "web-feedback",
    "deny",
    "audit",
    "bench",
    "msrv",
];

/// The targets whose client a release builds from a profile of its own
/// commit: the rows of `client-packages.yml` with a `profile:`, the rows of
/// `ci.yml`'s `pgo` matrix (tests hold the three together). Every one of
/// them needs a machine that runs its client (`docs/releasing.md` §"The
/// client's profile").
pub(crate) const PROFILED_TARGETS: [&str; 3] = [
    "aarch64-apple-darwin",
    "x86_64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
];

/// Where a release row may be built besides GitHub's own runners: the label
/// of the owner's runner its `away` names (`client-packages.yml`; a test
/// holds the two together). A row not listed builds on GitHub's alone.
pub(super) const OWN_RUNNERS: [(&str, &str); 3] = [
    ("x86_64-unknown-linux-gnu", "baylee-acenb-jammy"),
    ("x86_64-pc-windows-msvc", "baylee-bigace"),
    ("aarch64-apple-darwin", "baylee-vm"),
];

/// Where a target's client profile may be trained in CI: the label each
/// `pgo` row's `trainer` names (`ci.yml`). Not set up yet on the laptop and
/// the build PC (16.12.2026): until their switches are on, every profile is
/// trained by hand and awaited from the draft `client-profiles`.
pub(super) const TRAINERS: [(&str, &str); 3] = [
    ("aarch64-apple-darwin", "baylee-vm"),
    ("x86_64-unknown-linux-gnu", "baylee-acenb-gpu"),
    ("x86_64-pc-windows-msvc", "baylee-bigace-gpu"),
];

/// The parts of the server package (`ci.yml`'s `server-build` matrix, as
/// `baylee-server-package part` names them) and the one owner's runner they
/// may build on besides GitHub's `ubuntu-22.04`.
pub(super) const SERVER_PARTS: [&str; 5] = [
    "programs",
    "engine-standard",
    "engine-standard-loops",
    "engine-tower",
    "trees",
];
pub(super) const SERVER_RUNNER: &str = "baylee-acenb-jammy";

/// What a promotion has to find in its source run beyond what every one
/// does (a successful main push at this commit, `REQUIRED_JOBS`, the five
/// packages).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Evidence {
    /// A dry run's (`promote-ci`): the packages of any full main push.
    Promotion,
    /// A tag's: the version commit's release packages, built in `dist` with
    /// their engine components, every leg green on a runner its row may use;
    /// with `profiled`, also the client profiles and what each profiled row
    /// built from.
    Release { profiled: bool },
    /// A tag's server package: its five parts and the package made of them,
    /// built in that run where the server's rules say.
    Server,
}

impl Evidence {
    /// The words after `verify-run` or `resolve` that name it.
    pub(super) fn parse(words: &[&str]) -> Result<Self> {
        Ok(match words {
            [] => Self::Promotion,
            ["--release"] => Self::Release { profiled: false },
            ["--release", "--profiled"] => Self::Release { profiled: true },
            ["--server"] => Self::Server,
            _ => bail!("evidence is --release [--profiled] or --server"),
        })
    }
}

pub(super) struct Identity {
    pub repository: String,
    pub commit: String,
}
impl Identity {
    pub fn environment() -> Result<Self> {
        Ok(Self {
            repository: env::var("GITHUB_REPOSITORY")?,
            commit: env::var("GITHUB_SHA")?,
        })
    }
}

pub(super) fn gh(path: &str) -> Result<Value> {
    let output = Command::new("gh")
        .args(["api", path])
        .output()
        .context("running gh api")?;
    ensure!(
        output.status.success(),
        "gh api {path}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).context("invalid GitHub API JSON")
}

#[cfg(test)]
pub(super) fn trusted_run(run: &Value, identity: &Identity) -> bool {
    trusted_origin(run, identity) && run["conclusion"].as_str() == Some("success")
}

/// A finished main push of this repository at this commit, run by
/// `ci.yml`: where a release may come from, however it ended.
fn trusted_origin(run: &Value, identity: &Identity) -> bool {
    run["head_sha"].as_str() == Some(&identity.commit)
        && run["head_branch"].as_str() == Some("main")
        && run["event"].as_str() == Some("push")
        && run["status"].as_str() == Some("completed")
        && run["path"].as_str() == Some(".github/workflows/ci.yml")
        && run["repository"]["full_name"].as_str() == Some(&identity.repository)
        && run["head_repository"]["full_name"].as_str() == Some(&identity.repository)
}

/// A server package's job of a version commit's run (`ci.yml`).
fn server_job(name: &str) -> bool {
    name == "server-package"
        || name
            .strip_prefix("server-build (")
            .and_then(|rest| rest.strip_suffix(')'))
            .is_some_and(|part| SERVER_PARTS.contains(&part))
}

/// The one way a run that did not succeed still serves a client release: it
/// failed, and every job that neither passed nor was skipped is a server
/// package's. A failed server package holds no client back (#619), and its
/// parts keep `fail-fast` (one failed part cancels the rest rather than
/// leaving them hours on the laptop's one runner), so their failure is the run's.
/// Every client job is still held to having passed, by name
/// (`REQUIRED_JOBS`, and `release_evidence` for a tag).
fn only_the_server_package_failed(run: &Value, jobs: &[Value]) -> bool {
    run["conclusion"].as_str() == Some("failure")
        && jobs
            .iter()
            .filter(|job| !matches!(job["conclusion"].as_str(), Some("success" | "skipped")))
            .all(|job| job["name"].as_str().is_some_and(server_job))
}

pub(super) fn pages(
    api: &mut impl FnMut(&str) -> Result<Value>,
    path: &str,
    field: &str,
) -> Result<Vec<Value>> {
    let separator = if path.contains('?') { '&' } else { '?' };
    let mut all = Vec::new();
    for page in 1..=10_000 {
        let response = api(&format!("{path}{separator}per_page=100&page={page}"))?;
        let batch = response[field]
            .as_array()
            .with_context(|| format!("missing {field} list in GitHub response"))?;
        ensure!(batch.len() <= 100, "oversized GitHub page");
        all.extend_from_slice(batch);
        if batch.len() < 100 {
            return Ok(all);
        }
    }
    bail!("GitHub pagination did not terminate")
}

pub(super) fn unproven_jobs(jobs: &[Value]) -> Vec<&'static str> {
    REQUIRED_JOBS
        .into_iter()
        .filter(|name| {
            let prefix = format!("{name} (");
            let mut found = false;
            let all_green = jobs
                .iter()
                .filter(|job| {
                    job["name"]
                        .as_str()
                        .is_some_and(|n| n == *name || n.starts_with(&prefix))
                })
                .all(|job| {
                    found = true;
                    job["conclusion"].as_str() == Some("success")
                });
            !found || !all_green
        })
        .collect()
}

#[cfg(test)]
pub(super) fn verify_run(
    run: &str,
    identity: &Identity,
    api: &mut impl FnMut(&str) -> Result<Value>,
) -> Result<()> {
    verify_run_for(run, identity, api, Evidence::Promotion)
}

/// `verify_run`, and what `evidence` asks of the run on top.
pub(super) fn verify_run_for(
    run: &str,
    identity: &Identity,
    api: &mut impl FnMut(&str) -> Result<Value>,
    evidence: Evidence,
) -> Result<()> {
    ensure!(
        !run.is_empty() && run.bytes().all(|b| b.is_ascii_digit()),
        "invalid CI run ID"
    );
    let base = format!("repos/{}/actions/runs/{run}", identity.repository);
    let source = api(&base)?;
    ensure!(
        trusted_origin(&source, identity),
        "source must be a successful main push CI run for this repository and commit"
    );
    let jobs = pages(api, &format!("{base}/jobs?filter=latest"), "jobs")?;
    ensure!(
        source["conclusion"].as_str() == Some("success")
            || only_the_server_package_failed(&source, &jobs),
        "source must be a successful main push CI run for this repository and commit \
         (a failed server package is the one failure a client release passes over)"
    );
    let missing = unproven_jobs(&jobs);
    ensure!(
        missing.is_empty(),
        "CI run did not run and pass every release job (missing or not green: {}); tag a commit whose main CI ran in full",
        missing.join(", ")
    );
    let artifacts = pages(api, &format!("{base}/artifacts"), "artifacts")?;
    for (target, _) in TARGETS {
        ensure!(
            one_artifact(&artifacts, &format!("client-{target}")),
            "missing/expired/ambiguous {target} package; rerun CI on main at this commit"
        );
    }
    match evidence {
        Evidence::Promotion => Ok(()),
        Evidence::Release { profiled } => release_evidence(&jobs, &artifacts, profiled),
        Evidence::Server => server_evidence(&jobs, &artifacts),
    }
}

/// The artifact of this name that a download by name takes, the newest
/// (highest id; `actions/download-artifact` picks it so), is there and not
/// expired. A re-run of the failed jobs leaves the earlier attempt's beside
/// it under the same name (run 49514617940, 0.4.0: two
/// `profile-build-x86_64-unknown-linux-gnu`); two that cannot be told apart
/// are refused.
fn one_artifact(artifacts: &[Value], name: &str) -> bool {
    let mut matches: Vec<_> = artifacts
        .iter()
        .filter(|a| a["name"].as_str() == Some(name))
        .collect();
    matches.sort_by_key(|a| std::cmp::Reverse(a["id"].as_u64()));
    match matches.as_slice() {
        [] => false,
        [newest, rest @ ..] => {
            rest.first()
                .is_none_or(|next| newest["id"].as_u64() > next["id"].as_u64())
                && newest["expired"].as_bool() == Some(false)
        }
    }
}

/// The one job of this name ran, passed, and ran on GitHub's runners or on
/// the owner's runner labelled `own`: "built where the rules say". GitHub
/// files its own runners under the group `GitHub Actions`; the owner's carry
/// `self-hosted` and their label among the labels the job asked for.
fn job_ran_where_allowed(jobs: &[Value], name: &str, own: Option<&str>) -> Result<()> {
    let matches: Vec<_> = jobs
        .iter()
        .filter(|job| job["name"].as_str() == Some(name))
        .collect();
    ensure!(
        matches.len() == 1,
        "the version commit's run has no job {name}, or more than one: was it a release run (`chore(release)`)?"
    );
    let job = matches[0];
    ensure!(
        job["conclusion"].as_str() == Some("success"),
        "{name} did not pass in the version commit's run"
    );
    let labels: Vec<&str> = job["labels"].as_array().map_or_else(Vec::new, |labels| {
        labels.iter().filter_map(Value::as_str).collect()
    });
    let hosted = job["runner_group_name"].as_str() == Some("GitHub Actions")
        && !labels.contains(&"self-hosted");
    let owned = labels.contains(&"self-hosted") && own.is_some_and(|own| labels.contains(&own));
    ensure!(
        hosted || owned,
        "{name} ran on {:?} ({labels:?}), which its row may not build on",
        job["runner_name"].as_str().unwrap_or("an unknown runner")
    );
    Ok(())
}

fn label(table: &[(&str, &'static str)], target: &str) -> Option<&'static str> {
    table
        .iter()
        .find(|(row, _)| *row == target)
        .map(|(_, label)| *label)
}

/// What only the version commit's release path leaves: every leg of every
/// package row green where its row may build, the engine components a
/// release publishes, and with `profiled` the profiles and the record of
/// what each profiled row built from. A main push that missed the release
/// path has none of it, so its `package-check` builds are never a tag's.
fn release_evidence(jobs: &[Value], artifacts: &[Value], profiled: bool) -> Result<()> {
    for (target, _) in TARGETS {
        let own = label(&OWN_RUNNERS, target);
        for leg in [
            format!("packages / build ({target}, engine)"),
            format!("packages / build ({target}, renderer)"),
            format!("packages / package ({target})"),
        ] {
            job_ran_where_allowed(jobs, &leg, own)?;
        }
        let component = format!("engine-component-{target}");
        ensure!(
            one_artifact(artifacts, &component),
            "missing/expired/ambiguous {component}: the version commit's run built no release packages"
        );
    }
    if profiled {
        job_ran_where_allowed(jobs, "client-profile", None)?;
        ensure!(
            one_artifact(artifacts, "client-profile"),
            "missing/expired/ambiguous client-profile in the version commit's run"
        );
        for target in PROFILED_TARGETS {
            job_ran_where_allowed(jobs, &format!("pgo ({target})"), label(&TRAINERS, target))?;
            let record = format!("profile-build-{target}");
            ensure!(
                one_artifact(artifacts, &record),
                "missing/expired/ambiguous {record}: the {target} row was not built from its profile"
            );
        }
    }
    Ok(())
}

/// The server package's parts and the package, built in the version
/// commit's run on GitHub's `ubuntu-22.04` or the laptop's 22.04 container.
fn server_evidence(jobs: &[Value], artifacts: &[Value]) -> Result<()> {
    for part in SERVER_PARTS {
        job_ran_where_allowed(jobs, &format!("server-build ({part})"), Some(SERVER_RUNNER))?;
    }
    job_ran_where_allowed(jobs, "server-package", None)?;
    for name in ["server-package", "server-packer"] {
        ensure!(
            one_artifact(artifacts, name),
            "missing/expired/ambiguous {name} in the version commit's run"
        );
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn resolve(
    identity: &Identity,
    api: &mut impl FnMut(&str) -> Result<Value>,
) -> Result<String> {
    resolve_for(identity, api, Evidence::Promotion)
}

/// `resolve`, holding the run to `evidence`.
pub(super) fn resolve_for(
    identity: &Identity,
    api: &mut impl FnMut(&str) -> Result<Value>,
    evidence: Evidence,
) -> Result<String> {
    let response = api(&format!(
        "repos/{}/actions/workflows/ci.yml/runs?head_sha={}&event=push&branch=main&status=completed&per_page=100",
        identity.repository, identity.commit
    ))?;
    let runs = response["workflow_runs"]
        .as_array()
        .context("missing workflow_runs list")?;
    for run in runs {
        if trusted_origin(run, identity) {
            let id = run["id"]
                .as_u64()
                .context("invalid workflow run ID")?
                .to_string();
            // Deliberately fail on a newest matching run with incomplete gates;
            // do not silently fall back to another run's packages.
            verify_run_for(&id, identity, api, evidence)?;
            return Ok(id);
        }
    }
    bail!("no successful main CI at this commit; push and wait for CI before tagging")
}
