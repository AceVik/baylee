//! Which of the workspace's packages each CI test job builds and tests:
//! `test (<group>)` and `test-release (<group>)` in `ci.yml`, one job a
//! group, both suites with the same groups (`cargo dev ci-groups`).
//!
//! Until December 2026 the four test jobs each compiled the whole suite and
//! ran half of it (`--partition count:i/2`), and they were the run's long
//! pole: 70 to 85 minutes in run 49827964164, where everything else was done
//! after 42. The debug suite spent most of that running (22 to 42 minutes of
//! nextest against 7 to 24 of compiling), the optimized one compiling (25 to
//! 51 against 15 to 26). A group's job selects its packages with `-p`, so it
//! compiles only what they need and runs only their tests, and the groups are
//! balanced by what was measured (`docs/releasing.md` §"CI").
//!
//! Every workspace package is in exactly one group, or every job of the suite
//! fails before it builds anything: a crate nobody placed would otherwise go
//! untested without anyone seeing it, and a crate in two groups would be
//! tested twice. The training crates are in none, as before (owner,
//! 30.10.2026; [`NOT_CI`]).
//!
//! `-p` differs from `--workspace` in one more thing: cargo unifies features
//! over the packages a command selects, so a group builds what it tests with
//! the features its own packages ask for. The crates that turn features on in
//! each other share a group (the card tests and `baylee-engine/test-support`,
//! the client crates and `baylee-client-core/test-support`, the gateway and
//! `baylee-mcp/http`), and the game host turns its shipped `foresight` on for
//! its own tests. Compared on 16.12.2026, every package a group tests had the
//! features it had under `--workspace` but one: `rules` builds
//! `baylee-engine` without `fork`, `fuzz` and `test-support`. Its unit tests
//! do not notice (all three are `cfg(any(test, feature = …))` there); its two
//! integration tests and its bench build it without them.
use crate::{gate::BENCH_SMOKE, run};
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::collections::BTreeMap;

/// The groups and their packages, in `ci.yml`'s matrix order. A name ending
/// in `*` is every package that starts with the rest of it.
///
/// Measured on main (run 49501917390, 15.12.2026), the seconds of test time
/// each group's packages took in the debug suite, on four cores:
/// `docs/releasing.md` §"CI" has the table, with the compile times.
pub const GROUPS: [(&str, &[&str]); 5] = [
    // The card tests and the card crates they test: 2,100 s, no test longer
    // than one second, and the crates under them change seldom.
    ("cards", &["baylee-card-test*", "baylee-cards*"]),
    // The engine and the crates under the game host.
    (
        "rules",
        &[
            "baylee-engine",
            "baylee-core",
            "baylee-cardtext",
            "baylee-view",
            "baylee-record",
            "baylee-driver",
            "baylee-protocol",
            "baylee-deckio",
            "baylee-seal",
            "baylee-mana-net",
            "baylee-worker",
        ],
    ),
    // The game host and the AI whose tests play through it: the harness's
    // eight survival shards alone are 8 × 240 s.
    (
        "host",
        &[
            "baylee-gamehost",
            "baylee-ai",
            "baylee-advent",
            "baylee-challenges",
        ],
    ),
    // Everything a player runs: the client crates, the local engine and the
    // launcher. `every_file_decodes_whole_and_finite` alone is 435 s.
    (
        "client",
        &[
            "baylee-client*",
            // The shaders' budget: it reads the client's sources.
            "baylee-shader-lab",
            "baylee-dice",
            "baylee-avif",
            "baylee-audio",
            "baylee-call",
            "baylee-phone",
            "baylee-video",
            "baylee-camera",
            "baylee-media",
            "baylee-keyring",
            "baylee-engine-local",
            "baylee-engine-table",
            "baylee-local-host",
            "baylee-local-link",
            "baylee-metered",
            "baylee-party*",
            "baylee-world-client-core",
            "baylee-world-editor",
            "baylee-update",
        ],
    ),
    // The servers, which start each other's binaries (`reach.rs`'s
    // `STARTED_BY_PATH`), and the tools, which share their dependencies
    // (`baylee-train`, below `xtask` and the gateway's tests).
    (
        "servers",
        &[
            "baylee-gateway",
            // The host of a draft; only the gateway links it.
            "baylee-draft",
            // Its `http` transport, and the tests of it, are the gateway's
            // feature.
            "baylee-mcp",
            "baylee-agent",
            // The agent and engines a gateway brings along.
            "baylee-companions",
            "baylee-engine-runner",
            "baylee-engine-server",
            "baylee-seat",
            "baylee-seathost",
            "baylee-feedback",
            "baylee-db",
            "baylee-catalog",
            // A ban list off its own page, for the gateway and the tools.
            "baylee-banlists",
            "baylee-account",
            "baylee-account-page",
            "baylee-account-worker",
            "baylee-quick",
            "baylee-tower*",
            "baylee-world-engine",
            "baylee-world-model",
            "baylee-world-protocol",
            "baylee-world-server",
            // The Adventure smoke test, a client of a running stack.
            "baylee-world-smoke",
            "baylee-realm*",
            "baylee-lab",
            "baylee-runner",
            "baylee-perf",
            "baylee-dev-provision",
            "baylee-build",
            "baylee-dev",
            "baylee-tools",
            "baylee-ops",
            "baylee-package",
            "baylee-pgo",
            "baylee-deploy-hooks",
            "baylee-monitor",
            "xtask",
        ],
    ),
];

/// The packages CI does not build, lint or test (owner, 30.10.2026;
/// `docs/releasing.md` §"CI"): checked locally by the full gate.
pub const NOT_CI: [&str; 2] = ["baylee-train", "baylee-train-ops"];

/// Whether a member entry of [`GROUPS`] names a package.
fn matches(entry: &str, package: &str) -> bool {
    entry
        .strip_suffix('*')
        .map_or(entry == package, |prefix| package.starts_with(prefix))
}

/// The workspace's packages by group, every package in exactly one, in
/// [`GROUPS`]' order; or why not.
pub fn assign<'a>(
    packages: impl IntoIterator<Item = &'a str>,
) -> Result<Vec<(&'static str, Vec<String>)>> {
    let mut groups: Vec<(&'static str, Vec<String>)> =
        GROUPS.iter().map(|(name, _)| (*name, Vec::new())).collect();
    let mut unplaced = Vec::new();
    let mut twice = Vec::new();
    let mut used: BTreeMap<&str, usize> = BTreeMap::new();
    for package in packages {
        if NOT_CI.contains(&package) {
            continue;
        }
        let mut found: Vec<usize> = Vec::new();
        for (index, (_, entries)) in GROUPS.iter().enumerate() {
            for entry in entries.iter().filter(|entry| matches(entry, package)) {
                *used.entry(entry).or_default() += 1;
                if !found.contains(&index) {
                    found.push(index);
                }
            }
        }
        match found.as_slice() {
            [index] => groups[*index].1.push(package.to_owned()),
            [] => unplaced.push(package.to_owned()),
            several => twice.push(format!(
                "{package} ({})",
                several
                    .iter()
                    .map(|i| GROUPS[*i].0)
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        }
    }
    let stale: Vec<&str> = GROUPS
        .iter()
        .flat_map(|(_, entries)| entries.iter().copied())
        .filter(|entry| !used.contains_key(entry))
        .collect();
    ensure!(
        unplaced.is_empty(),
        "no CI group tests {}: add each to a group in crates/baylee-dev/src/ci_groups.rs",
        unplaced.join(", ")
    );
    ensure!(
        twice.is_empty(),
        "in more than one CI group: {}",
        twice.join("; ")
    );
    ensure!(
        stale.is_empty(),
        "CI group entries that name no package any more: {}",
        stale.join(", ")
    );
    for (name, packages) in &mut groups {
        ensure!(!packages.is_empty(), "the CI group {name} has no package");
        packages.sort();
    }
    Ok(groups)
}

/// The workspace as these commands need it: every package, and the benches
/// a test run starts once.
struct Workspace {
    packages: Vec<String>,
    /// `(package, bench)` for every `[[bench]]`.
    benches: Vec<(String, String)>,
}

impl Workspace {
    fn load() -> Result<Self> {
        let out = run::cargo_with(["metadata", "--no-deps", "--format-version", "1"])
            .output()
            .context("running cargo metadata")?;
        ensure!(out.status.success(), "cargo metadata failed");
        Self::read(&serde_json::from_slice(&out.stdout)?)
    }

    fn read(metadata: &Value) -> Result<Self> {
        let members: Vec<&str> = metadata["workspace_members"]
            .as_array()
            .context("cargo metadata without workspace_members")?
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let mut packages = Vec::new();
        let mut benches = Vec::new();
        for package in metadata["packages"].as_array().into_iter().flatten() {
            if !package["id"]
                .as_str()
                .is_some_and(|id| members.contains(&id))
            {
                continue;
            }
            let name = package["name"]
                .as_str()
                .context("a package without a name")?
                .to_owned();
            for target in package["targets"].as_array().into_iter().flatten() {
                let bench = target["kind"]
                    .as_array()
                    .is_some_and(|kinds| kinds.iter().any(|k| k == "bench"));
                if bench {
                    let bench = target["name"].as_str().context("a bench without a name")?;
                    benches.push((name.clone(), bench.to_owned()));
                }
            }
            packages.push(name);
        }
        Ok(Self { packages, benches })
    }

    /// The packages of one group.
    fn group(&self, group: &str) -> Result<Vec<String>> {
        assign(self.packages.iter().map(String::as_str))?
            .into_iter()
            .find(|(name, _)| *name == group)
            .map(|(_, packages)| packages)
            .with_context(|| {
                format!(
                    "no CI group {group}; the groups are {}",
                    GROUPS.map(|(name, _)| name).join(", ")
                )
            })
    }
}

/// `-p <package>` for each of a group's packages.
pub fn selection(group: &str) -> Result<Vec<String>> {
    Ok(with_packages(&[], &Workspace::load()?.group(group)?))
}

/// `args` with `-p <package>` for each package, before a `--` where there is
/// one: what follows it is the test binaries' own.
fn with_packages(args: &[String], packages: &[String]) -> Vec<String> {
    let at = args.iter().position(|a| a == "--").unwrap_or(args.len());
    let mut out = args[..at].to_vec();
    for package in packages {
        out.push("-p".into());
        out.push(package.clone());
    }
    out.extend_from_slice(&args[at..]);
    out
}

/// `cargo dev ci-groups`: every group and its packages, one line a group.
pub fn list() -> Result<i32> {
    let workspace = Workspace::load()?;
    for (name, packages) in assign(workspace.packages.iter().map(String::as_str))? {
        println!("{name} ({}): {}", packages.len(), packages.join(" "));
    }
    Ok(0)
}

/// `cargo dev ci-groups run <group> -- <cargo arguments>`: cargo with the
/// group's packages selected. Its exit code is cargo's.
pub fn run(group: &str, args: &[String]) -> Result<i32> {
    let packages = Workspace::load()?.group(group)?;
    eprintln!(
        "ci-groups: {group}, {} packages: {}",
        packages.len(),
        packages.join(" ")
    );
    Ok(run::code(run::status(&mut run::cargo_with(with_packages(
        args, &packages,
    )))))
}

/// `cargo dev ci-groups benches <group> -- <cargo test arguments>`: the
/// gate's benches ([`BENCH_SMOKE`]) that the group's packages own, once each
/// in criterion's test mode, with the group's packages selected so the build
/// is the one its tests used (the client's bench needs the client core's
/// `test-support`, which the client crates' tests turn on).
pub fn benches(group: &str, args: &[String]) -> Result<i32> {
    if args.iter().any(|a| a == "--") {
        bail!("`ci-groups benches` takes no test arguments after `--`");
    }
    let workspace = Workspace::load()?;
    let packages = workspace.group(group)?;
    let names: Vec<&str> = workspace
        .benches
        .iter()
        .filter(|(package, bench)| {
            packages.contains(package) && BENCH_SMOKE.contains(&bench.as_str())
        })
        .map(|(_, bench)| bench.as_str())
        .collect();
    if names.is_empty() {
        eprintln!("ci-groups: {group} has no bench to run");
        return Ok(0);
    }
    eprintln!(
        "ci-groups: {group} runs its benches once: {}",
        names.join(" ")
    );
    let mut args = args.to_vec();
    for name in names {
        args.push("--bench".into());
        args.push(name.into());
    }
    Ok(run::code(run::status(&mut run::cargo_with(with_packages(
        &args, &packages,
    )))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::BTreeSet, fs, path::Path};

    /// The checkout's workspace, read the way CI reads it.
    fn workspace() -> Workspace {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let out = run::cargo_with(["metadata", "--no-deps", "--format-version", "1"])
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(out.status.success(), "cargo metadata failed");
        Workspace::read(&serde_json::from_slice(&out.stdout).unwrap()).unwrap()
    }

    #[test]
    fn every_package_of_the_workspace_is_in_exactly_one_group() {
        let workspace = workspace();
        let groups = assign(workspace.packages.iter().map(String::as_str)).unwrap();
        let placed: Vec<&str> = groups
            .iter()
            .flat_map(|(_, packages)| packages.iter().map(String::as_str))
            .collect();
        let unique: BTreeSet<&str> = placed.iter().copied().collect();
        assert_eq!(placed.len(), unique.len(), "a package in two groups");
        let expected: BTreeSet<&str> = workspace
            .packages
            .iter()
            .map(String::as_str)
            .filter(|p| !NOT_CI.contains(p))
            .collect();
        assert_eq!(unique, expected);
        for training in NOT_CI {
            assert!(
                workspace.packages.iter().any(|p| p == training),
                "{training} is no package any more: NOT_CI and ci.yml's exclusions are stale"
            );
        }
    }

    #[test]
    fn a_package_nobody_placed_or_placed_twice_stops_every_job() {
        let error = assign(["baylee-engine", "baylee-new-thing"]).unwrap_err();
        assert!(error.to_string().contains("baylee-new-thing"), "{error}");
        // A prefix entry reaches a new card set or card-test crate by itself.
        let groups = assign(
            GROUPS
                .iter()
                .flat_map(|(_, entries)| entries.iter())
                .map(|e| e.trim_end_matches('*'))
                .chain(["baylee-cards-2031-q4", "baylee-card-tests-creatures-9"]),
        )
        .unwrap();
        let cards = &groups.iter().find(|(name, _)| *name == "cards").unwrap().1;
        assert!(cards.iter().any(|p| p == "baylee-cards-2031-q4"));
        assert!(cards.iter().any(|p| p == "baylee-card-tests-creatures-9"));
        // The training crates are no CI group's.
        assert!(
            groups
                .iter()
                .all(|(_, packages)| packages.iter().all(|p| !NOT_CI.contains(&p.as_str())))
        );
    }

    #[test]
    fn an_entry_that_names_no_package_is_refused() {
        let all: Vec<&str> = GROUPS
            .iter()
            .flat_map(|(_, entries)| entries.iter())
            .map(|e| e.trim_end_matches('*'))
            .filter(|e| *e != "baylee-monitor")
            .collect();
        let error = assign(all).unwrap_err();
        assert!(error.to_string().contains("baylee-monitor"), "{error}");
    }

    /// The crates that start each other's binaries by their path, or turn
    /// features on in each other, are tested in one job.
    #[test]
    fn what_belongs_together_is_one_group() {
        let workspace = workspace();
        let groups = assign(workspace.packages.iter().map(String::as_str)).unwrap();
        let group_of = |package: &str| {
            let (name, _) = groups
                .iter()
                .find(|(_, packages)| packages.iter().any(|p| p == package))
                .unwrap_or_else(|| panic!("{package} is in no group"));
            *name
        };
        for (binary, test) in crate::reach::STARTED_BY_PATH {
            assert_eq!(group_of(binary), group_of(test), "{binary} and {test}");
        }
        for together in [
            &[
                "baylee-gateway",
                "baylee-engine-server",
                "baylee-seat",
                "baylee-mcp",
            ][..],
            &[
                "baylee-card-testkit",
                "baylee-card-tests-misc",
                "baylee-cards",
            ],
            &["baylee-client", "baylee-client-table", "baylee-client-core"],
        ] {
            let first = group_of(together[0]);
            for package in together {
                assert_eq!(group_of(package), first, "{package} and {}", together[0]);
            }
        }
    }

    /// `ci.yml`'s two test matrices list exactly these groups, in this
    /// order: a group the workflow does not list would never run, and
    /// `baylee-tools`' `REQUIRED_JOBS` pins the same list from its side.
    #[test]
    fn the_workflow_runs_every_group_in_both_suites() {
        let workflow = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml"),
        )
        .unwrap();
        let names = GROUPS.map(|(name, _)| name);
        let line = format!("group: [{}]", names.join(", "));
        assert_eq!(
            workflow.lines().filter(|l| l.trim() == line).count(),
            2,
            "ci.yml's `test` and `test-release` matrices are `{line}`"
        );
    }

    #[test]
    fn packages_go_before_the_test_binaries_arguments() {
        let args: Vec<String> = ["nextest", "run", "--", "--exact", "x"]
            .map(String::from)
            .to_vec();
        let packages = vec!["a".to_owned(), "b".to_owned()];
        assert_eq!(
            with_packages(&args, &packages),
            ["nextest", "run", "-p", "a", "-p", "b", "--", "--exact", "x"]
        );
        assert_eq!(
            with_packages(&args[..2], &packages),
            ["nextest", "run", "-p", "a", "-p", "b"]
        );
    }

    /// Every bench the gate runs once is some package's, so some group runs
    /// it, and every other bench is one a test build cannot start: a new
    /// bench left off `BENCH_SMOKE` would never run in CI.
    #[test]
    fn every_bench_runs_once_in_exactly_one_group_but_fork() {
        let workspace = workspace();
        for name in BENCH_SMOKE {
            let owners = workspace.benches.iter().filter(|(_, b)| b == name).count();
            assert_eq!(owners, 1, "the bench {name}");
        }
        let rest: Vec<&str> = workspace
            .benches
            .iter()
            .map(|(_, b)| b.as_str())
            .filter(|b| !BENCH_SMOKE.contains(b))
            .collect();
        // `fork` needs the engine's `fork` feature (`required-features`).
        assert_eq!(rest, ["fork"]);
    }
}
