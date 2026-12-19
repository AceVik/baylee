use super::{artifacts as files, policy::*};
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, VecDeque},
    fs,
    path::Path,
};

const VERSION: &str = "0.1.0-beta.4";
fn identity() -> Identity {
    Identity {
        repository: "AceVik/baylee".into(),
        commit: "a".repeat(40),
    }
}
fn run() -> Value {
    json!({"id":123,"head_sha":"a".repeat(40),"head_branch":"main","event":"push","status":"completed","conclusion":"success","path":".github/workflows/ci.yml","repository":{"full_name":"AceVik/baylee"},"head_repository":{"full_name":"AceVik/baylee"}})
}
fn jobs() -> Vec<Value> {
    let mut jobs: Vec<_> = REQUIRED_JOBS
        .into_iter()
        .map(|name| json!({"name":name,"conclusion":"success"}))
        .collect();
    jobs.push(json!({"name":"build (macos-latest)","conclusion":"skipped"}));
    jobs
}

/// The test suites' rows in `REQUIRED_JOBS`, `(job, group)`.
fn required_rows() -> BTreeSet<(&'static str, &'static str)> {
    REQUIRED_JOBS
        .into_iter()
        .filter_map(|name| name.strip_suffix(')')?.split_once(" ("))
        .collect()
}

/// A job of `ci.yml` by its id: its lines up to the next job.
fn job_block<'a>(jobs: &'a str, id: &str) -> &'a str {
    let head = format!("\n  {id}:\n");
    let start = jobs
        .find(&head)
        .unwrap_or_else(|| panic!("ci.yml has no job {id}"))
        + head.len();
    let rest = &jobs[start..];
    let end = rest
        .lines()
        .scan(0, |at, line| {
            let here = *at;
            *at += line.len() + 1;
            Some((here, line))
        })
        .find(|(_, line)| {
            line.strip_prefix("  ")
                .and_then(|l| l.strip_suffix(':'))
                .is_some_and(|id| {
                    !id.is_empty()
                        && id
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                })
        })
        .map_or(rest.len(), |(at, _)| at);
    &rest[..end]
}
fn artifacts() -> Vec<Value> {
    TARGETS
        .into_iter()
        .map(|(t, _)| json!({"name":format!("client-{t}"),"expired":false}))
        .collect()
}
fn api(responses: Vec<Value>) -> impl FnMut(&str) -> Result<Value> {
    let mut responses: VecDeque<_> = responses.into();
    move |path| {
        responses
            .pop_front()
            .ok_or_else(|| anyhow::anyhow!("unexpected API call: {path}"))
    }
}
fn verify(jobs: &[Value], artifacts: &[Value]) -> Result<()> {
    verify_run(
        "123",
        &identity(),
        &mut api(vec![
            run(),
            json!({"jobs":jobs}),
            json!({"artifacts":artifacts}),
        ]),
    )
}

#[test]
fn only_complete_successful_main_pushes_from_this_repository_and_sha_are_trusted() {
    assert!(trusted_run(&run(), &identity()));
    for (field, value) in [
        ("event", json!("pull_request")),
        ("event", json!("workflow_dispatch")),
        ("head_branch", json!("feature")),
        ("head_sha", json!("b".repeat(40))),
        ("status", json!("in_progress")),
        ("conclusion", json!("failure")),
        ("conclusion", json!("cancelled")),
        ("path", json!(".github/workflows/evil.yml")),
        ("repository", json!({"full_name":"fork/baylee"})),
        ("head_repository", json!({"full_name":"fork/baylee"})),
    ] {
        let mut changed = run();
        changed[field] = value;
        assert!(!trusted_run(&changed, &identity()), "{field}");
        assert!(verify_run("123", &identity(), &mut api(vec![changed])).is_err());
    }
    for field in run().as_object().unwrap().keys().filter(|k| *k != "id") {
        let mut changed = run();
        changed.as_object_mut().unwrap().remove(field);
        assert!(!trusted_run(&changed, &identity()), "missing {field}");
    }
    for id in ["", "../123", "12/3", "１２３"] {
        verify_run(id, &identity(), &mut |_| -> Result<Value> {
            panic!("invalid run ID reached API")
        })
        .unwrap_err();
    }
}

#[test]
fn every_required_job_and_every_matrix_row_must_run_and_succeed() {
    assert!(unproven_jobs(&jobs()).is_empty());
    verify(&jobs(), &artifacts()).unwrap();
    for name in REQUIRED_JOBS {
        let missing: Vec<_> = jobs()
            .into_iter()
            .filter(|j| !j["name"].as_str().unwrap().starts_with(name))
            .collect();
        assert!(unproven_jobs(&missing).contains(&name));
        assert!(verify(&missing, &artifacts()).is_err());
    }
    for conclusion in ["skipped", "failure", "cancelled", "neutral", "timed_out"] {
        for (job, group) in required_rows() {
            let name = format!("{job} ({group})");
            let mut changed = jobs();
            changed.iter_mut().find(|j| j["name"] == name).unwrap()["conclusion"] =
                json!(conclusion);
            assert!(
                verify(&changed, &artifacts()).is_err(),
                "{name}: {conclusion}"
            );
        }
    }
    // One group's job proves nothing about another's, nor do the rows of the
    // layout before the groups (two partitions of the whole suite).
    let unproven = unproven_jobs(&[json!({"name":"test-release (cards)","conclusion":"success"})]);
    assert!(unproven.contains(&"test (cards)") && unproven.contains(&"test-release (rules)"));
    assert!(!unproven.contains(&"test-release (cards)"));
    let partitions: Vec<Value> = REQUIRED_JOBS
        .into_iter()
        .filter(|name| !name.contains(" ("))
        .map(|name| json!({"name":name,"conclusion":"success"}))
        .chain(
            [
                "test (1/2)",
                "test (2/2)",
                "test-release (1/2)",
                "test-release (2/2)",
            ]
            .map(|name| json!({"name":name,"conclusion":"success"})),
        )
        .collect();
    assert_eq!(unproven_jobs(&partitions).len(), required_rows().len());
}

/// `REQUIRED_JOBS` names every job of `ci.yml` it needs, and every row of the
/// two test suites' `group:` matrices: a group the workflow gains is a job a
/// release must wait for, and one it loses can no longer pass. `baylee-dev`'s
/// `ci_groups.rs` pins the same matrices to its groups.
#[test]
fn required_jobs_are_the_workflows_jobs_and_matrix_rows() {
    let workflow = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml"),
    )
    .unwrap();
    let jobs = workflow.split_once("\njobs:\n").unwrap().1;
    let ids: BTreeSet<_> = jobs
        .lines()
        .filter_map(|line| line.strip_prefix("  ").and_then(|v| v.strip_suffix(':')))
        .collect();
    for name in REQUIRED_JOBS {
        let id = name.split_once(" (").map_or(name, |(id, _)| id);
        assert!(ids.contains(id), "CI renamed required job {id}");
    }
    let mut rows = BTreeSet::new();
    for job in ["test", "test-release"] {
        let block = job_block(jobs, job);
        assert!(
            block.contains(&format!("name: {job} (${{{{ matrix.group }}}})")),
            "{job}'s rows are named `{job} (<group>)`"
        );
        let groups: Vec<&str> = block
            .lines()
            .filter_map(|l| l.trim().strip_prefix("group: [")?.strip_suffix(']'))
            .flat_map(|list| list.split(", "))
            .collect();
        assert!(!groups.is_empty(), "{job} has a `group:` matrix");
        for group in groups {
            assert!(rows.insert((job, group)), "{job} lists {group} twice");
        }
    }
    assert_eq!(rows, required_rows());
}

#[test]
fn artifact_set_is_complete_unique_and_explicitly_unexpired() {
    for index in 0..TARGETS.len() {
        let mut missing = artifacts();
        missing.remove(index);
        assert!(verify(&jobs(), &missing).is_err());
        let mut duplicate = artifacts();
        duplicate.push(duplicate[index].clone());
        assert!(verify(&jobs(), &duplicate).is_err());
        for expired in [json!(true), Value::Null, json!("false"), json!(0)] {
            let mut changed = artifacts();
            changed[index]["expired"] = expired;
            assert!(verify(&jobs(), &changed).is_err());
        }
    }
}

#[test]
fn pagination_checks_late_rows_and_resolution_does_not_fall_back() {
    let mut calls = Vec::new();
    let mut answers = VecDeque::from([
        json!({"jobs":vec![json!({"name":"other"});100]}),
        json!({"jobs":[{"name":"tail"}]}),
    ]);
    let collected = pages(
        &mut |path| {
            calls.push(path.to_owned());
            Ok(answers.pop_front().unwrap())
        },
        "jobs?filter=latest",
        "jobs",
    )
    .unwrap();
    assert_eq!(collected.len(), 101);
    assert_eq!(collected[100]["name"], "tail");
    assert_eq!(
        calls,
        [
            "jobs?filter=latest&per_page=100&page=1",
            "jobs?filter=latest&per_page=100&page=2"
        ]
    );
    assert!(pages(&mut |_| Ok(json!({})), "jobs", "jobs").is_err());
    assert!(pages(&mut |_| bail!("offline"), "jobs", "jobs").is_err());
    for field in ["head_sha", "event"] {
        let mut changed = run();
        changed[field] = json!("wrong");
        assert!(
            resolve(
                &identity(),
                &mut api(vec![json!({"workflow_runs":[changed]})])
            )
            .is_err()
        );
    }
    assert_eq!(
        resolve(
            &identity(),
            &mut api(vec![
                json!({"workflow_runs":[run()]}),
                run(),
                json!({"jobs":jobs()}),
                json!({"artifacts":artifacts()})
            ])
        )
        .unwrap(),
        "123"
    );
    assert!(
        resolve(
            &identity(),
            &mut api(vec![
                json!({"workflow_runs":[run(),run()]}),
                run(),
                json!({"jobs":[]})
            ])
        )
        .is_err()
    );
}

fn package(directory: &Path, target: &str) -> files::Names {
    let names = files::names(VERSION, target).unwrap();
    for name in names.files() {
        fs::write(directory.join(name), format!("fixture contents: {name}")).unwrap();
    }
    files::write(directory, VERSION, target, "123", &identity(), "dist").unwrap();
    names
}

#[test]
fn every_target_roundtrips_and_names_match_the_installer_contract() {
    let mut installers = BTreeSet::new();
    for (target, _) in TARGETS {
        let tmp = tempfile::tempdir().unwrap();
        let names = package(tmp.path(), target);
        files::verify(tmp.path(), VERSION, target, "123", &identity()).unwrap();
        for name in names.installers {
            assert!(
                !Path::new(&name)
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("zip")
                        || extension.eq_ignore_ascii_case("gz"))
            );
            installers.insert(name);
        }
    }
    assert_eq!(
        installers,
        [
            "Baylee-0.1.0-beta.4-aarch64.dmg",
            "Baylee-Setup-0.1.0-beta.4-x64.exe",
            "Baylee-Setup-0.1.0-beta.4-arm64.exe",
            "Baylee-0.1.0-beta.4-x86_64.AppImage",
            "Baylee-0.1.0-beta.4-aarch64.AppImage",
            "baylee_0.1.0-beta.4_amd64.deb",
            "baylee_0.1.0-beta.4_arm64.deb"
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    );
    for version in ["../evil", "1.2.3\nextra", "1.2.3/a", "$(id)"] {
        assert!(files::names(version, TARGETS[0].0).is_err());
    }
    assert!(files::names(VERSION, "../../evil").is_err());
}

#[test]
fn every_identity_field_and_each_payload_is_verified() {
    let target = "x86_64-pc-windows-msvc";
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let names = package(dir, target);
    let path = dir.join(&names.manifest);
    let original: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    for (field, value) in [
        ("commit", json!("b".repeat(40))),
        ("version", json!("0.1.0-beta.3")),
        ("target", json!("aarch64-pc-windows-msvc")),
        ("run_id", json!("124")),
        ("repository", json!("fork/baylee")),
        ("schema", json!(1)),
        ("archive", json!("../payload.zip")),
        ("sha256", json!("0".repeat(64))),
        ("installers", json!({})),
        (
            "installers",
            json!({names.installers[0].clone():"0".repeat(64)}),
        ),
        ("extra", json!(true)),
    ] {
        let mut changed = original.clone();
        changed[field] = value;
        fs::write(&path, serde_json::to_vec(&changed).unwrap()).unwrap();
        assert!(
            files::verify(dir, VERSION, target, "123", &identity()).is_err(),
            "{field}"
        );
    }
    fs::write(&path, serde_json::to_vec(&original).unwrap()).unwrap();
    files::verify(dir, VERSION, target, "123", &identity()).unwrap();
    for name in names.files() {
        let path = dir.join(name);
        let original = fs::read(&path).unwrap();
        fs::write(&path, b"tampered executable").unwrap();
        assert!(files::verify(dir, VERSION, target, "123", &identity()).is_err());
        fs::write(path, original).unwrap();
    }
}

#[test]
fn missing_extra_nonregular_files_and_modified_checksums_are_rejected() {
    let target = TARGETS[0].0;
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let names = package(dir, target);
    fs::write(dir.join("extra.exe"), b"extra").unwrap();
    assert!(files::verify(dir, VERSION, target, "123", &identity()).is_err());
    fs::remove_file(dir.join("extra.exe")).unwrap();
    for name in names.files() {
        let path = dir.join(format!("{name}.sha256"));
        let saved = fs::read(&path).unwrap();
        fs::write(&path, b"wrong").unwrap();
        assert!(files::verify(dir, VERSION, target, "123", &identity()).is_err());
        fs::remove_file(&path).unwrap();
        assert!(files::verify(dir, VERSION, target, "123", &identity()).is_err());
        fs::create_dir(&path).unwrap();
        assert!(files::verify(dir, VERSION, target, "123", &identity()).is_err());
        fs::remove_dir(&path).unwrap();
        fs::write(path, saved).unwrap();
    }
    #[cfg(unix)]
    {
        let name = &names.installers[0];
        let saved = fs::read(dir.join(name)).unwrap();
        fs::remove_file(dir.join(name)).unwrap();
        std::os::unix::fs::symlink(&names.archive, dir.join(name)).unwrap();
        assert!(files::verify(dir, VERSION, target, "123", &identity()).is_err());
        fs::remove_file(dir.join(name)).unwrap();
        fs::write(dir.join(name), saved).unwrap();
    }
    fs::remove_file(dir.join(&names.installers[1])).unwrap();
    assert!(files::verify(dir, VERSION, target, "123", &identity()).is_err());
}

#[test]
fn installer_table_requires_every_verified_checksum() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    for (target, _) in TARGETS {
        package(dir, target);
    }
    let table = files::installer_sums(dir, VERSION).unwrap();
    assert_eq!(table.lines().count(), 9);
    let name = "Baylee-0.1.0-beta.4-aarch64.dmg";
    assert!(table.contains(&format!(
        "| `{name}` | `{}` |",
        files::digest(&dir.join(name)).unwrap()
    )));
    let sidecar = dir.join(format!("{name}.sha256"));
    let saved = fs::read(&sidecar).unwrap();
    fs::write(&sidecar, format!("{}  other.dmg\n", "0".repeat(64))).unwrap();
    assert!(files::installer_sums(dir, VERSION).is_err());
    fs::write(&sidecar, saved).unwrap();
    fs::write(dir.join(name), b"tampered").unwrap();
    assert!(files::installer_sums(dir, VERSION).is_err());
    fs::remove_file(sidecar).unwrap();
    assert!(files::installer_sums(dir, VERSION).is_err());
    fs::write(dir.join("known"), b"abc").unwrap();
    assert_eq!(
        files::digest(&dir.join("known")).unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

fn rust_sources(directory: &Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_sources(&path, files);
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
}

/// One alias's command line from `.cargo/config.toml`.
fn cargo_alias(root: &Path, name: &str) -> String {
    let config = fs::read_to_string(root.join(".cargo/config.toml")).unwrap();
    let prefix = format!("{name} = \"");
    config
        .lines()
        .find_map(|line| line.strip_prefix(&prefix)?.strip_suffix('"'))
        .unwrap_or_else(|| panic!("no cargo alias {name}"))
        .to_owned()
}

/// A package row builds its two halves apart (`client-packages.yml`): the
/// renderer's three programs and the engine are together what `build-client`
/// builds, each with the whole workspace as the selection.
#[test]
fn the_two_halves_build_what_build_client_builds() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let bins = |alias: &str| -> (String, BTreeSet<String>) {
        let words: Vec<String> = cargo_alias(&root, alias)
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        let bins = words
            .windows(2)
            .filter(|pair| pair[0] == "--bin")
            .map(|pair| pair[1].clone())
            .collect();
        let rest = words
            .iter()
            .enumerate()
            .filter(|(i, w)| *w != "--bin" && (*i == 0 || words[i - 1] != "--bin"))
            .map(|(_, w)| w.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        (rest, bins)
    };
    let (whole, all) = bins("build-client");
    let (front, renderer) = bins("build-client-front");
    let (back, engine) = bins("build-engine");
    assert_eq!(whole, "build --locked --workspace");
    assert_eq!(
        (front.as_str(), back.as_str()),
        (whole.as_str(), whole.as_str())
    );
    assert!(renderer.is_disjoint(&engine));
    assert_eq!(
        renderer.union(&engine).cloned().collect::<BTreeSet<_>>(),
        all
    );
    assert_eq!(engine, BTreeSet::from(["baylee-engine-local".to_owned()]));
}

/// What the package workflow uploads besides a row's packages is no
/// `client-*` artifact, the pattern `release.yml` downloads and signs: the
/// halves hand on `handoff-<part>-<target>` and the key `engine-key-<target>`.
#[test]
fn only_packages_and_engine_components_are_client_artifacts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workflow = fs::read_to_string(root.join(".github/workflows/client-packages.yml")).unwrap();
    let names: BTreeSet<&str> = workflow
        .lines()
        .filter_map(|l| l.trim().strip_prefix("name: "))
        .filter(|name| name.contains("${{"))
        .collect();
    let client: BTreeSet<&str> = names
        .iter()
        .copied()
        .filter(|n| n.starts_with("client-"))
        .collect();
    assert_eq!(
        client,
        BTreeSet::from([
            "client-${{ env.PACKAGE_NAME }}",
            "client-engine-component-${{ env.PACKAGE_NAME }}",
            "client-legacy-${{ env.PACKAGE_NAME }}",
        ])
    );
    for name in [
        "handoff-${{ env.HALF }}-${{ matrix.target }}",
        "engine-key-${{ matrix.target }}",
    ] {
        assert!(names.contains(name), "{name}");
    }
    assert!(workflow.contains("pattern: handoff-*-${{ matrix.target }}"));
}

/// Where a row's renderer builds decides where its legs run, what each
/// builds (`HALF`) and which job packs the row (`PACK`). It is the row's
/// `away`, written once a row, and every job reads it from there, so no leg
/// can think its row runs elsewhere.
#[test]
fn where_a_row_builds_is_its_away_alone() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workflow = fs::read_to_string(root.join(".github/workflows/client-packages.yml")).unwrap();
    // A release build: a version commit's run on main (or a dispatch from
    // main that asks for one), the one run whose packages a tag promotes.
    let release = "inputs.release && github.ref == 'refs/heads/main' && \
                   (github.event_name == 'push' || github.event_name == 'workflow_dispatch')";
    let vm = format!(
        "(vars.MACOS_RUNNER == 'self-hosted' && (github.event_name == 'push' && \
         github.ref == 'refs/heads/main' || github.event_name == 'workflow_dispatch') || \
         vars.MACOS_RELEASE_RUNNER == 'self-hosted' && {release}) && \
         '[\"self-hosted\",\"macOS\",\"ARM64\",\"baylee-vm\"]'"
    );
    // The Mac row.
    assert_eq!(workflow.matches(&vm).count(), 1);
    assert!(workflow.contains(&format!(
        "vars.WINDOWS_RELEASE_RUNNER == 'self-hosted' && {release} && \
         '[\"self-hosted\",\"Windows\",\"X64\",\"baylee-bigace\"]'"
    )));
    assert!(workflow.contains(&format!(
        "vars.LINUX_CLIENT_RUNNER == 'self-hosted' && (github.event_name == 'workflow_dispatch' || \
         {release}) && '[\"self-hosted\",\"Linux\",\"X64\",\"baylee-acenb-jammy\"]'"
    )));
    // Each row's owner's runner is the one `release verify-run` lets it
    // build on, and no tag builds a row any more: it promotes. A row that
    // may not build away says so (`away: ''`).
    let mut row_target = None;
    let mut away_rows = Vec::new();
    for line in workflow.lines().map(str::trim) {
        if let Some(target) = line.strip_prefix("target: ") {
            row_target = Some(target);
        } else if let Some(away) = line.strip_prefix("away: ") {
            let target = row_target.expect("a row names its target first");
            assert!(!away.contains("refs/tags/"), "{target}: {away}");
            match OWN_RUNNERS.iter().find(|(row, _)| *row == target) {
                Some((_, own)) => {
                    assert!(away.contains(&format!("\"{own}\"]'")), "{target}: {away}");
                    away_rows.push(target);
                }
                None => assert_eq!(away, "''", "{target} may not build away"),
            }
        }
    }
    for line in workflow
        .lines()
        .filter(|l| l.contains("vars.") && l.contains("_RUNNER"))
    {
        assert!(line.trim_start().starts_with("away: "), "{line}");
    }
    assert_eq!(
        away_rows.len(),
        3,
        "Linux x64, Windows x64 and the Mac row can build away: {away_rows:?}"
    );
    assert_eq!(
        workflow
            .lines()
            .filter(|l| l.trim_start().starts_with("away: "))
            .count(),
        TARGETS.len(),
        "every row names its `away`"
    );
}

/// A row is packed by its renderer on GitHub's image or, when the renderer
/// was built on the owner's machines, by `package`, with the same steps:
/// every step the build anchors, `package` runs by its alias.
#[test]
fn both_jobs_that_pack_a_row_pack_it_alike() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workflow = fs::read_to_string(root.join(".github/workflows/client-packages.yml")).unwrap();
    let (build, package) = workflow.split_once(FIRST_PACKAGE_JOB).unwrap();
    // A step is a `      - ` line; a row (`          - &linux-x64`) is not.
    let anchored: Vec<&str> = build
        .lines()
        .filter_map(|l| l.strip_prefix("      - &"))
        .collect();
    let aliased: Vec<&str> = package
        .lines()
        .filter_map(|l| l.strip_prefix("      - *"))
        .collect();
    assert_eq!(
        anchored,
        [
            "version",
            "stage",
            "glibc",
            "check",
            "package",
            "component",
            "client",
            "legacy",
            "compatibility"
        ]
    );
    assert_eq!(aliased, anchored);
    // A renderer that packs takes its own engine half's part, and nothing
    // but the engine is awaited.
    assert!(workflow.contains("cargo tools release handoff await \"$PACKAGE_TARGET\""));
}

/// The first package job of `client-packages.yml`: the build jobs stand
/// above it, the package jobs from it on.
const FIRST_PACKAGE_JOB: &str = "\n  package-linux-x64:\n";

/// Each row is built by a job of its own and packed by one that needs only
/// that job (`build-<row>`, `package-<row>`), so no row's packages wait for
/// another row's build (0.4.3: Linux and Windows x64 waited 40 minutes for
/// the Intel Mac). The ten jobs are one recipe: the first of each kind
/// anchors every key but its row, the others alias each one, the rows are
/// `TARGETS` in order, and every row names every field. The names are the
/// ones `release verify-run` looks for (`packages / build (<target>,
/// engine)`, `packages / package (<target>)`).
#[test]
fn every_row_is_built_and_packed_by_jobs_of_its_own() {
    let workflow = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/client-packages.yml"),
    )
    .unwrap();
    let jobs = workflow.split_once("\njobs:\n").unwrap().1;
    let ids: Vec<&str> = jobs
        .lines()
        .filter_map(|line| line.strip_prefix("  ")?.strip_suffix(':'))
        .filter(|id| !id.starts_with([' ', '#']))
        .collect();
    let of =
        |kind: &str| -> Vec<&str> { ids.iter().filter_map(|id| id.strip_prefix(kind)).collect() };
    let rows = of("build-");
    assert_eq!(rows, of("package-"), "a package job for each build job");
    assert_eq!(ids.len(), 2 * rows.len(), "no other job: {ids:?}");
    assert!(ids[..rows.len()].iter().all(|id| id.starts_with("build-")));
    assert_eq!(FIRST_PACKAGE_JOB, format!("\n  package-{}:\n", rows[0]));
    jobs_share_one_recipe(
        jobs,
        "build",
        &rows,
        "build (${{ matrix.target }}, ${{ matrix.part }})",
    );
    jobs_share_one_recipe(jobs, "package", &rows, "package (${{ matrix.target }})");

    let mut targets = Vec::new();
    for (at, row) in rows.iter().enumerate() {
        let build = job_block(jobs, &format!("build-{row}"));
        let first = at == 0;
        let env = if first { "&row-env" } else { "*row-env" };
        assert_eq!(job_value(build, "env"), env, "build-{row}");
        let parts = if first {
            "&parts [engine, renderer]"
        } else {
            "*parts"
        };
        assert!(
            build.contains(&format!("\n        part: {parts}\n")),
            "build-{row}"
        );
        // The row, anchored by its own name, with every field.
        let (_, rest) = build
            .split_once(&format!("\n          - &{row}\n"))
            .unwrap_or_else(|| panic!("build-{row} anchors its row as {row}"));
        let (keys, values): (Vec<&str>, Vec<&str>) = rest
            .lines()
            .map_while(|l| l.strip_prefix("            ")?.split_once(": "))
            .unzip();
        assert_eq!(
            keys,
            ["os", "target", "mac", "profile", "timeout", "away"],
            "{row}"
        );
        targets.push(values[1]);

        let package = job_block(jobs, &format!("package-{row}"));
        assert_eq!(job_value(package, "env"), "*row-env", "package-{row}");
        assert_eq!(job_value(package, "needs"), format!("build-{row}"));
        assert!(
            package.contains(&format!("\n          - *{row}\n")),
            "package-{row}"
        );
    }
    assert_eq!(targets, TARGETS.map(|(target, _)| target));
}

/// A job's own key, `    key: value`.
fn job_value<'a>(block: &'a str, key: &str) -> &'a str {
    block
        .lines()
        .find_map(|l| {
            l.strip_prefix("    ")?
                .strip_prefix(key)?
                .strip_prefix(": ")
        })
        .unwrap_or_else(|| panic!("no {key} in {block}"))
}

/// The jobs `<kind>-<row>` are the first one's recipe: it anchors what they
/// share, under the display `name`, and each other one aliases it and has no
/// step of its own.
fn jobs_share_one_recipe(jobs: &str, kind: &str, rows: &[&str], name: &str) {
    let first = job_block(jobs, &format!("{kind}-{}", rows[0]));
    assert!(
        job_value(first, "name").ends_with(&format!(" {name}")),
        "{first}"
    );
    for key in ["name", "if", "runs-on", "timeout-minutes", "steps"] {
        let anchored = job_value(first, key);
        let anchor = anchored
            .strip_prefix('&')
            .and_then(|rest| rest.split(' ').next())
            .unwrap_or_else(|| panic!("the first {kind} job anchors {key}: {anchored}"));
        for row in &rows[1..] {
            let block = job_block(jobs, &format!("{kind}-{row}"));
            assert_eq!(
                job_value(block, key),
                format!("*{anchor}"),
                "{kind}-{row}: {key}"
            );
            assert!(!block.contains("\n      - "), "{kind}-{row} has own steps");
        }
    }
    for row in rows {
        let block = job_block(jobs, &format!("{kind}-{row}"));
        assert!(block.contains("\n      fail-fast: false\n"), "{kind}-{row}");
    }
}

#[cfg(unix)]
/// The packaging itself is `package`'s test; here, that every release build
/// makes the seat bridge it then packs (beta.6 shipped without it).
#[test]
fn every_release_build_makes_the_seat_bridge() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workflow = fs::read_to_string(root.join(".github/workflows/client-packages.yml")).unwrap();
    assert!(
        workflow
            .lines()
            .any(|l| l.contains("cargo build-client ")
                && l.contains("--profile \"$PACKAGE_PROFILE\""))
    );
    // A release, with or without the client's profile, builds `dist`; only
    // a main push's packages, never shipped, build the quicker check.
    assert!(workflow.contains(
        "PACKAGE_PROFILE: ${{ (inputs.release || inputs.client-profile != '') && 'dist' || 'package-check' }}"
    ));
    for program in ["baylee-seat", "baylee-engine-local"] {
        assert!(cargo_alias(&root, "build-client").contains(&format!("--bin {program}")));
    }
}

/// The workspace crates these crates link, themselves included, through every
/// normal dependency table, target-specific ones included (a crate outside
/// `crates/<name>`, such as a card set, ends its branch).
fn workspace_closure(root: &Path, crates: &[&str]) -> BTreeSet<String> {
    let dependencies = |name: &str| -> Vec<String> {
        let manifest = fs::read_to_string(root.join("crates").join(name).join("Cargo.toml"))
            .unwrap_or_default();
        let mut normal = false;
        let mut found = Vec::new();
        for line in manifest.lines() {
            if line.starts_with('[') {
                normal = line.ends_with("dependencies]")
                    && !line.contains("dev-dependencies")
                    && !line.contains("build-dependencies");
            } else if normal {
                // A renamed dependency names its crate in `package`, as
                // `keyring = { package = "baylee-keyring", ... }` does.
                let renamed = line
                    .split_once("package = \"")
                    .and_then(|(_, rest)| rest.split_once('"'))
                    .map(|(crate_name, _)| crate_name);
                let key = line.split(['.', ' ', '=']).next().unwrap_or_default();
                let name = renamed.unwrap_or(key);
                if name.starts_with("baylee-") {
                    found.push(name.to_owned());
                }
            }
        }
        found
    };
    let mut closure = BTreeSet::new();
    let mut queue: VecDeque<String> = crates.iter().map(|c| (*c).to_owned()).collect();
    while let Some(name) = queue.pop_front() {
        if closure.insert(name.clone()) {
            queue.extend(dependencies(&name));
        }
    }
    closure
}

/// A release row without a client profile builds the
/// renderer's largest crates at more codegen units than `dist`'s one
/// (`UNPROFILED_UNITS`, each a `--config` in `client-packages.yml`). Only
/// that: two or three units (the owner's limit for what ships, 30.10.2026),
/// for crates the renderer links and the local engine does not, so the
/// engine half, its key and the dependencies the cache holds stay as `dist`
/// makes them. Only the step that builds such a row's programs passes them;
/// a profiled row's `pgo client ship` never does (its profile matches only
/// the names one unit gives), and the Mac row is a profiled one (an
/// unprofiled one lost more to `dsymutil` than it saved, 19.12.2026).
#[test]
fn an_unprofiled_release_row_changes_only_its_renderer_crates() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let renderer = workspace_closure(&root, &["baylee-client"]);
    let engine = workspace_closure(&root, &["baylee-engine-local"]);
    assert!(engine.contains("baylee-engine"), "{engine:?}");
    let settings = super::profile::UNPROFILED_UNITS;
    for setting in settings {
        let (name, units) = setting
            .strip_prefix("profile.dist.package.")
            .and_then(|rest| rest.split_once(".codegen-units="))
            .unwrap_or_else(|| panic!("{setting} is not a crate's codegen units in dist"));
        let units: u32 = units.parse().unwrap();
        assert!((2..=3).contains(&units), "{name}: {units} units");
        assert!(renderer.contains(name), "{name} is no renderer crate");
        assert!(
            !engine.contains(name),
            "{name} is built into the local engine"
        );
    }
    let workflow = fs::read_to_string(root.join(".github/workflows/client-packages.yml")).unwrap();
    let recipe = settings
        .map(|setting| format!("--config {setting}"))
        .join(" ");
    let passing: Vec<&str> = workflow
        .split("\n      - ")
        .filter(|step| step.contains("--config"))
        .collect();
    assert_eq!(passing.len(), 1, "one step passes a --config");
    let step = passing[0];
    assert!(step.contains("name: Build the desktop programs"), "{step}");
    assert!(
        step.contains("THREE_UNITS: ${{ inputs.release && !matrix.profile }}")
            && step.contains(&format!(
                "if [[ \"$THREE_UNITS\" == true ]]; then\n            recipe=({recipe})\n"
            )),
        "{step}"
    );
    assert_eq!(step.matches("\"${recipe[@]}\"").count(), 2, "{step}");
    assert!(!step.contains("pgo client ship"), "{step}");
}

/// `cargo check-client` checks every target of the shipped client's crates on
/// every platform, since the servers and tools are built for Linux `x86_64`
/// only. A client crate that carries a platform `cfg` and is missing from the
/// alias would have its tests meet only that one platform. Pointer width is
/// not a platform difference here: every target is 64-bit.
#[test]
fn client_check_covers_every_platform_cfg() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let check = cargo_alias(&root, "check-client");
    let words: Vec<_> = check.split_whitespace().collect();
    let checked: BTreeSet<_> = words
        .windows(2)
        .filter(|pair| pair[0] == "-p")
        .map(|pair| pair[1].to_owned())
        .collect();

    let client = workspace_closure(
        &root,
        &[
            "baylee-client",
            "baylee-update",
            "baylee-seat",
            "baylee-engine-local",
        ],
    );
    assert!(
        client.contains("baylee-engine"),
        "the walk found {client:?}"
    );

    // `cfg`, `cfg!` and `cfg_attr`, over line breaks inside the brackets;
    // a manifest's `[target.'cfg(…)'.dependencies]` counts as well.
    let platform = regex::Regex::new(
        r"(?s)cfg(?:_attr)?!?\([^\]]{0,300}?\b(target_os|target_arch|target_family|target_env|target_vendor|windows|unix)\b",
    )
    .unwrap();
    let mut needed = BTreeSet::new();
    for name in &client {
        let mut files = Vec::new();
        rust_sources(&root.join("crates").join(name), &mut files);
        let manifest = fs::read_to_string(root.join("crates").join(name).join("Cargo.toml"))
            .unwrap_or_default();
        if manifest
            .lines()
            .any(|line| line.starts_with("[target.'cfg("))
            || files
                .iter()
                .any(|file| platform.is_match(&fs::read_to_string(file).unwrap_or_default()))
        {
            needed.insert(name.clone());
        }
    }
    assert!(
        needed.contains("baylee-keyring"),
        "the scan found {needed:?}"
    );
    let missing: Vec<_> = needed.difference(&checked).collect();
    assert!(missing.is_empty(), "add to check-client: {missing:?}");
    let foreign: Vec<_> = checked.difference(&client).collect();
    assert!(foreign.is_empty(), "not part of the client: {foreign:?}");
}

#[test]
fn help_aliases_succeed_without_ci_environment_or_package_files() {
    let temporary = tempfile::tempdir().unwrap();
    let missing_root = temporary.path().join("absent");
    for flag in ["--help", "-h"] {
        super::run(&missing_root, &[flag.into()]).unwrap();
    }
    assert!(!missing_root.exists());
    assert!(super::run(&missing_root, &["unknown-command".into()]).is_err());
}

/// `cargo deny` and `cargo audit` ignore the same advisories. The audit
/// action reads no `deny.toml`, so the list is written twice, and it drifted
/// once: RUSTSEC-2026-0387 reached `audit` only after it had failed a run.
#[test]
fn deny_and_audit_ignore_the_same_advisories() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ids = |text: &str| -> BTreeSet<String> {
        regex::Regex::new(r"RUSTSEC-\d{4}-\d{4}")
            .unwrap()
            .find_iter(text)
            .map(|m| m.as_str().to_owned())
            .collect()
    };
    let deny = fs::read_to_string(root.join("deny.toml")).unwrap();
    let ignored = deny
        .split_once("ignore = [")
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(list, _)| list)
        .expect("deny.toml has an advisories ignore list");
    // Only the quoted entries, not the ids the comments mention.
    let deny_ids: BTreeSet<String> = ignored
        .lines()
        .filter(|line| line.trim_start().starts_with('"'))
        .flat_map(ids)
        .collect();
    let workflow = fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
    let audit_line = workflow
        .lines()
        .find(|line| line.trim_start().starts_with("ignore: RUSTSEC-"))
        .expect("the audit job lists what it ignores");
    assert!(!deny_ids.is_empty());
    assert_eq!(ids(audit_line), deny_ids);
}

/// Every x86 build uses v2 and the canonical updater target on every desktop.
#[test]
fn all_desktop_rows_build_once_and_x86_uses_v2() {
    let workflow = include_str!("../../../../.github/workflows/client-packages.yml");
    let rows: Vec<_> = workflow
        .lines()
        .filter_map(|line| line.strip_prefix("            target: "))
        .collect();
    assert_eq!(rows.len(), TARGETS.len());
    assert!(!workflow.contains("BAYLEE_TARGET_VARIANT"));
    for (target, _) in TARGETS {
        assert!(rows.contains(&target), "{target}");
        if target.starts_with("x86_64-") {
            let triple = target.to_ascii_uppercase().replace('-', "_");
            assert!(workflow.contains(&format!(
                "CARGO_TARGET_{triple}_RUSTFLAGS: -Ctarget-cpu=x86-64-v2\n"
            )));
        }
    }
}

/// A stand-in launcher: a shell script with `body`, in `dir`.
#[cfg(unix)]
fn launcher(dir: &Path, body: &str) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let program = dir.join("baylee-client");
    fs::write(&program, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    program
}

/// The 0.2.3 release's start test: the client logged its line within the
/// limit, and the loop woke only after it (there the VM stood for 240 s;
/// here one wait, 3 s, outlasts the limit, 300 ms, so a loaded machine still
/// writes the line in time). The log is read then, and the line counts; the
/// check before 28.11.2026 failed here. The launcher's own child (the
/// client) is ended with it, though the launcher never ends it.
#[cfg(unix)]
#[test]
fn a_line_logged_before_a_stall_past_the_limit_still_counts_and_nothing_outlives_the_check() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("client.pid");
    let program = launcher(
        dir.path(),
        &format!(
            "sleep 300 &\necho $! > '{}'\necho 'INFO assets from /Applications/Baylee.app/Contents/MacOS/assets'\nwait",
            pid_file.display()
        ),
    );
    super::check::started_within(
        &program,
        Path::new("/Applications/Baylee.app/Contents/MacOS/assets"),
        std::time::Duration::from_millis(300),
        std::time::Duration::from_secs(3),
    )
    .expect("the line is in the log");
    let client = fs::read_to_string(&pid_file).unwrap().trim().to_owned();
    let gone = (0..50).any(|_| {
        let alive = std::process::Command::new("kill")
            .args(["-0", &client])
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if alive {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        !alive
    });
    assert!(gone, "the client {client} outlived the check");
}

/// Without the line the check fails and says why: no line in time, or a
/// launcher that ended first.
#[cfg(unix)]
#[test]
fn a_start_without_the_line_fails_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let expect = Path::new("/Applications/Baylee.app/Contents/MacOS/assets");
    let silent = launcher(
        dir.path(),
        "echo 'INFO assets from /somewhere/else'\nexec sleep 300",
    );
    let error = super::check::started_within(
        &silent,
        expect,
        std::time::Duration::from_millis(1),
        std::time::Duration::from_millis(500),
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("no such line in 1ms"), "{error}");
    let ended = launcher(dir.path(), "exit 3");
    let error = super::check::started_within(
        &ended,
        expect,
        std::time::Duration::from_secs(60),
        std::time::Duration::from_millis(500),
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("the launcher ended first"), "{error}");
}

const RUSTC_VV: &str = "rustc 1.100.1 (20ddd0171 2026-11-25)
binary: rustc
commit-hash: 20ddd01716a87c0fcf06ae4752d85a4abc15bcdf
commit-date: 2026-11-25
host: aarch64-apple-darwin
release: 1.100.1
LLVM version: 23.1.5
";
const PROFILED: &str = "12a98cea80dd746671e08a0711dd8fbdc49cc7e8";

/// A release's `out` with the arm Mac's profile, and the record its row wrote
/// (`pgo client ship`) in the folder its artifact downloads to.
fn profiled_release(dir: &Path) -> (std::path::PathBuf, std::path::PathBuf, String) {
    let out = dir.join("out");
    let builds = dir.join("profile-builds");
    let row = builds.join("profile-build-aarch64-apple-darwin");
    fs::create_dir_all(&out).unwrap();
    fs::create_dir_all(&row).unwrap();
    let name = format!("client-aarch64-apple-darwin-{PROFILED}.profdata");
    fs::write(out.join(&name), b"counts").unwrap();
    super::profile::record(&out.join(&name), "aarch64-apple-darwin", "", RUSTC_VV, &row).unwrap();
    (out, builds, name)
}

/// A release's `out` and records with the Linux x86-64 profile, built from by
/// the main row and its `-v2` fallback, and the arm Mac's.
fn shared_profile_release(dir: &Path) -> (std::path::PathBuf, std::path::PathBuf, String) {
    let (out, builds, _) = profiled_release(dir);
    let name = format!("client-x86_64-unknown-linux-gnu-{PROFILED}.profdata");
    fs::write(out.join(&name), b"linux counts").unwrap();
    for (row, variant) in [
        ("profile-build-x86_64-unknown-linux-gnu", ""),
        ("profile-build-x86_64-unknown-linux-gnu-v2", "v2"),
    ] {
        let row = builds.join(row);
        fs::create_dir_all(&row).unwrap();
        super::profile::record(
            &out.join(&name),
            "x86_64-unknown-linux-gnu",
            variant,
            RUSTC_VV,
            &row,
        )
        .unwrap();
    }
    (out, builds, name)
}

/// A target's main row and its fallback build from one profile: it is
/// attached and named once, and each row says how it is rebuilt.
#[test]
fn a_variant_row_builds_from_its_targets_profile() {
    let dir = tempfile::tempdir().unwrap();
    let (out, builds, name) = shared_profile_release(dir.path());
    let mac = format!("client-aarch64-apple-darwin-{PROFILED}.profdata");
    let (mac_sha, sha) = (
        files::digest(&out.join(&mac)).unwrap(),
        files::digest(&out.join(&name)).unwrap(),
    );
    let section = super::profile::notes(&out, &builds, PROFILED, "v0.2.5-beta.o1").unwrap();
    assert!(
        section.contains(&format!(
            "The Apple silicon and Linux x86-64 clients are built with profile-guided optimisation, \
             so rebuilding them needs their profiles. The profiles are attached: `{mac}`, SHA-256 \
             `{mac_sha}`; `{name}`, SHA-256 `{sha}`."
        )),
        "{section}"
    );
    assert!(section.contains(
        "- Linux x86-64: `cargo tools pgo client ship <profile> --target x86_64-unknown-linux-gnu`, \
         then `cargo tools package client target/x86_64-unknown-linux-gnu/dist …`.\n\
         - Linux x86-64 (`-v2`): `cargo tools pgo client ship <profile> --target \
         x86_64-unknown-linux-gnu`, with that row's `BAYLEE_TARGET_VARIANT=v2` and `-Ctarget-cpu`, \
         then `cargo tools package client target/x86_64-unknown-linux-gnu/dist …`.\n"
    ));
    assert!(out.join(format!("{name}.sha256")).exists());
    // The same row twice is still refused.
    let again = builds.join("profile-build-x86_64-unknown-linux-gnu-v2-again");
    fs::create_dir_all(&again).unwrap();
    super::profile::record(
        &out.join(&name),
        "x86_64-unknown-linux-gnu",
        "v2",
        RUSTC_VV,
        &again,
    )
    .unwrap();
    let error = super::profile::notes(&out, &builds, PROFILED, "v0.2.5-beta.o1")
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("two records for the Linux x86-64 (`-v2`) row"),
        "{error}"
    );
}

/// A version commit trains the profile of every row marked for one, and
/// only those: `ci.yml`'s `pgo` rows, the `profile:` values in
/// `client-packages.yml` and `PROFILED_TARGETS` (what `profiles-await` and
/// `release verify-run --release --profiled` ask for) are one set, each value
/// the row's own target, and each `pgo` row trains only on the runner
/// `verify-run` lets it (`TRAINERS`), switched by a variable of its own.
#[test]
fn the_release_fetches_exactly_the_profiles_its_rows_build_from() {
    let workflows = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let packages = fs::read_to_string(workflows.join("client-packages.yml")).unwrap();
    let ci = fs::read_to_string(workflows.join("ci.yml")).unwrap();
    let mut marked = BTreeSet::new();
    let mut row_target = None;
    for line in packages.lines().map(str::trim) {
        if let Some(target) = line.strip_prefix("target: ") {
            row_target = Some(target.to_owned());
        } else if let Some(profile) = line.strip_prefix("profile: ") {
            // A row without a profile says so.
            if profile == "''" {
                continue;
            }
            assert_eq!(
                row_target.as_deref(),
                Some(profile),
                "a row builds from its own target's profile"
            );
            marked.insert(profile.to_owned());
        }
    }
    assert!(marked.contains("aarch64-apple-darwin"), "{marked:?}");
    let listed: BTreeSet<String> = PROFILED_TARGETS.iter().map(|t| (*t).to_owned()).collect();
    assert_eq!(listed, marked);
    let pgo = job_block(ci.split_once("\njobs:\n").unwrap().1, "pgo");
    assert!(pgo.contains("name: pgo (${{ matrix.target }})"), "{pgo}");
    let mut trained = BTreeSet::new();
    let mut row_target = None;
    for line in pgo.lines().map(str::trim) {
        if let Some(target) = line.strip_prefix("- target: ") {
            row_target = Some(target.to_owned());
            trained.insert(target.to_owned());
        } else if let Some(trainer) = line.strip_prefix("trainer: ") {
            let target = row_target.take().expect("a pgo row names its target first");
            let (_, label) = TRAINERS.iter().find(|(row, _)| *row == target).unwrap();
            assert!(
                trainer.starts_with("${{ vars.")
                    && trainer.contains("_TRAINING_RUNNER == 'self-hosted' && '[\"self-hosted\",")
                    && trainer.ends_with(&format!("\"{label}\"]' || '' }}}}")),
                "{target}: {trainer}"
            );
        }
    }
    assert_eq!(trained, marked);
}

/// The section written by hand for 0.2.3-beta.o1, now from the row's record,
/// and the profile's checksum beside it in the `sha256sum` form of every other.
#[test]
fn a_profiled_release_gets_the_profiles_checksum_and_the_rebuilding_section() {
    let dir = tempfile::tempdir().unwrap();
    let (out, builds, name) = profiled_release(dir.path());
    let sha = files::digest(&out.join(&name)).unwrap();
    let section = super::profile::notes(&out, &builds, PROFILED, "v0.2.3-beta.o1").unwrap();
    assert_eq!(
        section,
        format!(
            "## Rebuilding this release\n\n\
             The Apple silicon client is built with profile-guided optimisation, so rebuilding it needs its profile. \
             The profile is attached: `{name}`, SHA-256 `{sha}`. It holds only call counts from the synthetic training \
             scenes of `cargo tools pgo client`, and no player data.\n\n\
             - Source: commit `{PROFILED}` (tag `v0.2.3-beta.o1`).\n\
             - Toolchain: Rust 1.100.1 (`20ddd0171 2026-11-25`) with `llvm-tools`. Another compiler version changes \
             every symbol, and the profile then matches nothing.\n\
             - Environment: as in `.github/workflows/client-packages.yml` (`BAYLEE_RELEASE_BUILD=1` and the two public \
             report URLs).\n\
             - Apple silicon: `cargo tools pgo client ship <profile> --target aarch64-apple-darwin`, then \
             `cargo tools package client target/aarch64-apple-darwin/dist …`.\n\
             - Every other row: `cargo build-client --profile dist --target <triple> \
             --config profile.dist.package.baylee-client.codegen-units=3 \
             --config profile.dist.package.baylee-client-table.codegen-units=3`.\n\n\
             Bit-for-bit identical archives are not verified yet. The build stamp names the CI run, and paths, \
             timestamps and signatures still differ (`docs/releasing.md`).\n"
        )
    );
    assert_eq!(
        fs::read_to_string(out.join(format!("{name}.sha256"))).unwrap(),
        format!("{sha}  {name}\n")
    );
}

/// Only the profile a row built from goes out, and a profiled release names it.
#[test]
fn a_profile_the_rows_did_not_build_from_stops_the_notes() {
    let notes = |dir: &Path, commit: &str| {
        let (out, builds) = (dir.join("out"), dir.join("profile-builds"));
        super::profile::notes(&out, &builds, commit, "v0.2.3-beta.o1")
            .map_err(|why| why.to_string())
    };
    // Another file under the profile's name than the row built from.
    let dir = tempfile::tempdir().unwrap();
    let (out, _, name) = profiled_release(dir.path());
    fs::write(out.join(&name), b"other counts").unwrap();
    let error = notes(dir.path(), PROFILED).unwrap_err();
    assert!(error.contains("is not the profile"), "{error}");
    // The profile missing.
    fs::remove_file(out.join(&name)).unwrap();
    let error = notes(dir.path(), PROFILED).unwrap_err();
    assert!(error.contains("the release lacks"), "{error}");
    // A profile of another commit beside the one the row built from.
    let dir = tempfile::tempdir().unwrap();
    let (out, _, _) = profiled_release(dir.path());
    fs::write(
        out.join("client-x86_64-pc-windows-msvc-0000000000000000000000000000000000000000.profdata"),
        b"x",
    )
    .unwrap();
    let error = notes(dir.path(), PROFILED).unwrap_err();
    assert!(error.contains("no row built from it"), "{error}");
    // A record of another commit than the release's.
    let dir = tempfile::tempdir().unwrap();
    profiled_release(dir.path());
    let error = notes(dir.path(), &"b".repeat(40)).unwrap_err();
    assert!(
        error.contains("not client-aarch64-apple-darwin-bbbb"),
        "{error}"
    );
    // A profiled release whose row left no record.
    let dir = tempfile::tempdir().unwrap();
    let (_, builds, _) = profiled_release(dir.path());
    fs::remove_dir_all(&builds).unwrap();
    let error = notes(dir.path(), PROFILED).unwrap_err();
    assert!(error.contains("no row says it did"), "{error}");
    // A release without a profile (`BAYLEE_CLIENT_PROFILE=off`) carrying one.
    let error = notes(dir.path(), "").unwrap_err();
    assert!(error.contains("without a profile carries one"), "{error}");
}

/// A release without a profile gets no section and publishes no profile.
#[test]
fn a_release_without_a_profile_gets_no_section() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    fs::create_dir_all(&out).unwrap();
    fs::write(
        out.join("baylee-client-0.2.3-beta.o1-aarch64-apple-darwin.zip"),
        b"zip",
    )
    .unwrap();
    let section = super::profile::notes(
        &out,
        &dir.path().join("profile-builds"),
        "",
        "v0.2.3-beta.o1",
    )
    .unwrap();
    assert_eq!(section, "");
    assert_eq!(
        super::profile::assets(&out, "out").unwrap(),
        "out/baylee-client-0.2.3-beta.o1-aarch64-apple-darwin.zip\n"
    );
}

/// `publish` uploads what `release assets` lists: what the release's globs took
/// before, and the client's profiles with their checksums; no manifest, no notes.
#[test]
fn the_assets_are_the_packages_their_checksums_signatures_and_profiles() {
    let dir = tempfile::tempdir().unwrap();
    let (out, builds, name) = profiled_release(dir.path());
    super::profile::notes(&out, &builds, PROFILED, "v0.2.3-beta.o1").unwrap();
    for file in [
        "baylee-client-0.2.3-beta.o1-aarch64-apple-darwin.zip",
        "baylee-client-0.2.3-beta.o1-aarch64-apple-darwin.zip.sig",
        "baylee-client-0.2.3-beta.o1-aarch64-apple-darwin.zip.sha256",
        "baylee-client-0.2.3-beta.o1-x86_64-unknown-linux-gnu.tar.gz",
        "Baylee-0.2.3-beta.o1-aarch64.dmg",
        "Baylee-Setup-0.2.3-beta.o1-x64.exe",
        "Baylee-0.2.3-beta.o1-x86_64.AppImage",
        "baylee_0.2.3-beta.o1_amd64.deb",
        "aarch64-apple-darwin.manifest.json",
    ] {
        fs::write(out.join(file), b"x").unwrap();
    }
    let listed = super::profile::assets(&out, "out/").unwrap();
    let mut expected = vec![
        "Baylee-0.2.3-beta.o1-aarch64.dmg".to_owned(),
        "Baylee-0.2.3-beta.o1-x86_64.AppImage".to_owned(),
        "Baylee-Setup-0.2.3-beta.o1-x64.exe".to_owned(),
        "baylee-client-0.2.3-beta.o1-aarch64-apple-darwin.zip".to_owned(),
        "baylee-client-0.2.3-beta.o1-aarch64-apple-darwin.zip.sha256".to_owned(),
        "baylee-client-0.2.3-beta.o1-aarch64-apple-darwin.zip.sig".to_owned(),
        "baylee-client-0.2.3-beta.o1-x86_64-unknown-linux-gnu.tar.gz".to_owned(),
        "baylee_0.2.3-beta.o1_amd64.deb".to_owned(),
        name.clone(),
        format!("{name}.sha256"),
    ];
    expected.sort();
    let expected = expected
        .iter()
        .fold(String::new(), |list, file| list + "out/" + file + "\n");
    assert_eq!(listed, expected);
    // `publish` takes each line only if it passes its guard (release.yml).
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workflow = fs::read_to_string(root.join(".github/workflows/release.yml")).unwrap();
    let pattern = workflow
        .split("[[ $asset =~ ")
        .nth(1)
        .and_then(|rest| rest.split(" ]]").next())
        .expect("publish's guard");
    let guard = regex::Regex::new(pattern).unwrap();
    for line in listed.lines() {
        assert!(guard.is_match(line), "{line} fails {pattern}");
    }
    assert!(!guard.is_match("--clobber") && !guard.is_match("/etc/passwd"));
    assert!(!guard.is_match("out/../notes.md") && !guard.is_match("out/a/b.zip"));
}

/// The profiled row hands on the record `pgo client ship` wrote, under the name
/// the notes job downloads (`profile-build-*` in release.yml), and adds
/// nothing to its packages.
#[test]
fn the_profiled_row_hands_on_what_it_built_from() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let packages = fs::read_to_string(root.join(".github/workflows/client-packages.yml")).unwrap();
    assert!(
        packages.contains("name: profile-build-${{ env.PACKAGE_NAME }}")
            && packages.contains(&format!(
                "path: target/${{{{ matrix.target }}}}/dist/{}",
                super::profile::RECORD
            )),
        "client-packages.yml uploads no profile record"
    );
    let release = fs::read_to_string(root.join(".github/workflows/release.yml")).unwrap();
    assert!(
        release.contains("pattern: profile-build-*") && release.contains("path: profile-builds")
    );
}

/// A job of a version commit's run as the jobs API shows it: its name, how it
/// ended and where it ran.
fn leg(name: &str, conclusion: &str, labels: &[&str]) -> Value {
    let hosted = !labels.contains(&"self-hosted");
    json!({"name": name, "conclusion": conclusion, "labels": labels,
           "runner_group_name": if hosted { "GitHub Actions" } else { "Default" },
           "runner_name": if hosted { "GitHub Actions 1000036138" } else { "owner" }})
}

/// Every job of a version commit's release run, each where a release built
/// it in 0.4.1 (the Mac rows in the VM, Linux x64 in acenb's container,
/// Windows x64 on bigace), the profiles trained by hand.
fn release_jobs() -> Vec<Value> {
    let mut jobs = jobs();
    for (target, _) in TARGETS {
        let own = OWN_RUNNERS.iter().find(|(row, _)| *row == target);
        let renderer: Vec<&str> = own.map_or_else(
            || vec!["ubuntu-24.04"],
            |(_, label)| vec!["self-hosted", label],
        );
        jobs.push(leg(
            &format!("packages / build ({target}, engine)"),
            "success",
            &["ubuntu-24.04"],
        ));
        jobs.push(leg(
            &format!("packages / build ({target}, renderer)"),
            "success",
            &renderer,
        ));
        jobs.push(leg(
            &format!("packages / package ({target})"),
            "success",
            &["ubuntu-24.04"],
        ));
    }
    for target in PROFILED_TARGETS {
        jobs.push(leg(
            &format!("pgo ({target})"),
            "success",
            &["ubuntu-24.04"],
        ));
    }
    jobs.push(leg("client-profile", "success", &["ubuntu-24.04"]));
    jobs
}

fn release_artifacts() -> Vec<Value> {
    let mut artifacts = artifacts();
    for (target, _) in TARGETS {
        artifacts
            .push(json!({"name": format!("client-engine-component-{target}"), "expired": false}));
    }
    for target in PROFILED_TARGETS {
        artifacts.push(json!({"name": format!("profile-build-{target}"), "expired": false}));
    }
    artifacts.push(json!({"name": "client-profile", "expired": false}));
    artifacts
}

fn verify_as(evidence: Evidence, jobs: &[Value], artifacts: &[Value]) -> Result<()> {
    verify_run_for(
        "123",
        &identity(),
        &mut api(vec![
            run(),
            json!({"jobs":jobs}),
            json!({"artifacts":artifacts}),
        ]),
        evidence,
    )
}

/// A tag promotes only what the version commit's release path left: every
/// package leg green where its row may build, the engine components, and
/// with profiles the profiles and each profiled row's record. A main push
/// that missed the path (its `package-check` packages and nothing else)
/// passes a dry run's promotion and no tag's.
#[test]
fn a_tag_promotes_only_a_version_commits_release_run() {
    let profiled = Evidence::Release { profiled: true };
    verify_as(profiled, &release_jobs(), &release_artifacts()).unwrap();
    verify_as(
        Evidence::Release { profiled: false },
        &release_jobs(),
        &release_artifacts(),
    )
    .unwrap();
    // An ordinary main push: green, six packages, nothing of the release path.
    verify_as(Evidence::Promotion, &jobs(), &artifacts()).unwrap();
    assert!(verify_as(Evidence::Release { profiled: false }, &jobs(), &artifacts()).is_err());
    assert!(verify_as(profiled, &jobs(), &artifacts()).is_err());

    // Each piece of evidence is needed: a missing, expired or doubled
    // component or record, the profiles themselves.
    let artifacts = release_artifacts();
    for at in TARGETS.len()..artifacts.len() {
        let mut missing = artifacts.clone();
        let gone = missing.remove(at);
        assert!(
            verify_as(profiled, &release_jobs(), &missing).is_err(),
            "{gone}"
        );
        let mut expired = artifacts.clone();
        expired[at]["expired"] = json!(true);
        assert!(
            verify_as(profiled, &release_jobs(), &expired).is_err(),
            "{gone}"
        );
        let mut doubled = artifacts.clone();
        doubled.push(artifacts[at].clone());
        assert!(
            verify_as(profiled, &release_jobs(), &doubled).is_err(),
            "{gone}"
        );
    }
    // Without profiles, their records and training are not asked for.
    let unprofiled: Vec<Value> = release_artifacts()
        .into_iter()
        .filter(|a| {
            let name = a["name"].as_str().unwrap();
            !name.starts_with("profile-build-") && name != "client-profile"
        })
        .collect();
    verify_as(
        Evidence::Release { profiled: false },
        &release_jobs(),
        &unprofiled,
    )
    .unwrap();
    assert!(verify_as(profiled, &release_jobs(), &unprofiled).is_err());

    // Every leg must have run and passed.
    let legs = release_jobs();
    for at in jobs().len()..legs.len() {
        let name = legs[at]["name"].as_str().unwrap().to_owned();
        let mut missing = legs.clone();
        missing.remove(at);
        assert!(
            verify_as(profiled, &missing, &release_artifacts()).is_err(),
            "{name}"
        );
        for conclusion in ["skipped", "failure", "cancelled"] {
            let mut changed = legs.clone();
            changed[at]["conclusion"] = json!(conclusion);
            assert!(
                verify_as(profiled, &changed, &release_artifacts()).is_err(),
                "{name}: {conclusion}"
            );
        }
    }
}

/// "Built where the rules say": a leg ran on GitHub's runners, or on the
/// owner's runner its row may use (`OWN_RUNNERS`, the label of its `away`),
/// a profile was trained on GitHub's (where `pgo` does nothing) or the
/// runner its row's switch names (`TRAINERS`). Any other self-hosted runner,
/// or one claiming GitHub's group with `self-hosted`, is refused.
#[test]
fn every_release_leg_ran_on_a_runner_its_row_may_use() {
    let profiled = Evidence::Release { profiled: true };
    let with = |name: &str, labels: &[&str]| -> Vec<Value> {
        let mut jobs = release_jobs();
        let at = jobs.iter().position(|j| j["name"] == name).unwrap();
        jobs[at] = leg(name, "success", labels);
        jobs
    };
    let check = |jobs: Vec<Value>| verify_as(profiled, &jobs, &release_artifacts());
    // Rows that may build away, and those that may not.
    check(with(
        "packages / build (x86_64-pc-windows-msvc, renderer)",
        &["self-hosted", "Windows", "X64", "baylee-bigace"],
    ))
    .unwrap();
    check(with(
        "packages / build (x86_64-pc-windows-msvc, renderer)",
        &["windows-latest"],
    ))
    .unwrap();
    for (name, labels) in [
        (
            "packages / build (x86_64-pc-windows-msvc, renderer)",
            &["self-hosted", "Linux", "X64", "baylee-acenb-jammy"][..],
        ),
        (
            "packages / build (aarch64-pc-windows-msvc, renderer)",
            &["self-hosted", "Windows", "X64", "baylee-bigace"],
        ),
        (
            "packages / build (aarch64-unknown-linux-gnu, engine)",
            &["self-hosted", "Linux", "X64", "baylee-acenb"],
        ),
        (
            "packages / package (aarch64-apple-darwin)",
            &["self-hosted", "macOS", "ARM64", "baylee-vm", "evil"][..1],
        ),
        (
            "client-profile",
            &["self-hosted", "Linux", "X64", "baylee-acenb"],
        ),
        (
            "pgo (x86_64-unknown-linux-gnu)",
            &["self-hosted", "Linux", "X64", "baylee-acenb-jammy"],
        ),
    ] {
        assert!(check(with(name, labels)).is_err(), "{name} on {labels:?}");
    }
    for (target, label) in TRAINERS {
        check(with(&format!("pgo ({target})"), &["self-hosted", label])).unwrap();
    }
    // GitHub's group is not enough when the job asked for `self-hosted`.
    let mut jobs = release_jobs();
    let at = jobs
        .iter()
        .position(|j| j["name"] == "packages / package (aarch64-pc-windows-msvc)")
        .unwrap();
    jobs[at]["labels"] = json!(["self-hosted", "elsewhere"]);
    jobs[at]["runner_group_name"] = json!("GitHub Actions");
    assert!(verify_as(profiled, &jobs, &release_artifacts()).is_err());
}

/// The tag's server package comes from the version commit's run: its five
/// parts green on GitHub's `ubuntu-22.04` or acenb's 22.04 container, the
/// package checked there, and both it and its packer still to be had.
#[test]
fn a_tag_takes_the_server_package_only_from_where_its_parts_were_built() {
    let mut jobs = jobs();
    for part in SERVER_PARTS {
        jobs.push(leg(
            &format!("server-build ({part})"),
            "success",
            &["ubuntu-22.04"],
        ));
    }
    jobs.push(leg("server-package", "success", &["ubuntu-24.04"]));
    let mut artifacts = artifacts();
    for name in ["server-package", "server-packer"] {
        artifacts.push(json!({"name": name, "expired": false}));
    }
    verify_as(Evidence::Server, &jobs, &artifacts).unwrap();
    let mut jammy = jobs.clone();
    let at = jammy
        .iter()
        .position(|j| j["name"] == "server-build (programs)")
        .unwrap();
    jammy[at] = leg(
        "server-build (programs)",
        "success",
        &["self-hosted", SERVER_RUNNER],
    );
    verify_as(Evidence::Server, &jammy, &artifacts).unwrap();
    jammy[at] = leg(
        "server-build (programs)",
        "success",
        &["self-hosted", "baylee-bigace"],
    );
    assert!(verify_as(Evidence::Server, &jammy, &artifacts).is_err());
    for at in self::jobs().len()..jobs.len() {
        let mut changed = jobs.clone();
        changed[at]["conclusion"] = json!("failure");
        assert!(verify_as(Evidence::Server, &changed, &artifacts).is_err());
        let mut missing = jobs.clone();
        missing.remove(at);
        assert!(verify_as(Evidence::Server, &missing, &artifacts).is_err());
    }
    for name in ["server-package", "server-packer"] {
        let without: Vec<Value> = artifacts
            .iter()
            .filter(|a| a["name"] != name)
            .cloned()
            .collect();
        assert!(
            verify_as(Evidence::Server, &jobs, &without).is_err(),
            "{name}"
        );
    }
    // The client release does not need it, and a plain main push has none.
    assert!(verify_as(Evidence::Server, &self::jobs(), &self::artifacts()).is_err());
    for words in [
        &[][..],
        &["--release"],
        &["--release", "--profiled"],
        &["--server"],
    ] {
        Evidence::parse(words).unwrap();
    }
    for words in [
        &["--profiled"][..],
        &["--server", "--release"],
        &["--release", "x"],
    ] {
        assert!(Evidence::parse(words).is_err(), "{words:?}");
    }
}

/// A tag ships only `dist` packages: the manifest names the cargo profile
/// (schema 3), and a package that names another one, or none (schema 2,
/// from before 17.12.2026), passes a dry run's promotion and no tag's.
#[test]
fn a_tag_ships_only_packages_built_in_dist() {
    let target = "x86_64-unknown-linux-gnu";
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let names = package(dir, target);
    let verify = |profile: Option<&str>| {
        files::verify_built_in(dir, VERSION, target, "123", &identity(), profile)
    };
    verify(Some("dist")).unwrap();
    verify(None).unwrap();
    assert!(verify(Some("package-check")).is_err());
    let path = dir.join(&names.manifest);
    let original: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        (original["schema"].clone(), original["profile"].clone()),
        (json!(3), json!("dist"))
    );
    // Another profile written by its build: fine for a dry run, not a tag.
    let mut checked = original.clone();
    checked["profile"] = json!("package-check");
    fs::write(&path, serde_json::to_vec(&checked).unwrap()).unwrap();
    verify(None).unwrap();
    assert!(verify(Some("dist")).is_err());
    // Schema 2 names none; schema 3 must.
    let mut old = original.clone();
    old.as_object_mut().unwrap().remove("profile");
    old["schema"] = json!(2);
    fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
    verify(None).unwrap();
    assert!(verify(Some("dist")).is_err());
    old["schema"] = json!(3);
    fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
    assert!(verify(None).is_err());
    for profile in ["", "../dist", "Dist"] {
        assert!(files::write(dir, VERSION, target, "123", &identity(), profile).is_err());
    }
}

/// The steps of `job` in a workflow, each its `      - ` line and what
/// follows up to the next one.
fn steps(job: &str) -> Vec<&str> {
    job.split("\n      - ").skip(1).collect()
}

/// A job of a workflow by its id, without its comments (and the next job's,
/// which `job_block` keeps at its end).
fn code(jobs: &str, id: &str) -> String {
    job_block(jobs, id)
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A version commit is one condition: the push the concurrency group keeps
/// apart is the one whose run builds the release (`changes`' `release`),
/// read by GitHub so the message never reaches the shell; a dispatch from
/// main may ask for the same. Its packages build in release mode from this
/// commit's profiles, after `client-profile` and only once it passed; the
/// profiles are trained beside the tests and taken by a job that compiles
/// nothing with the token that reads the draft.
#[test]
fn a_version_commit_is_one_condition_and_builds_what_a_tag_ships() {
    let ci = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml"),
    )
    .unwrap();
    let test = "github.event_name == 'push' && startsWith(github.event.head_commit.message, 'chore(release)')";
    let group = ci
        .lines()
        .find_map(|l| l.trim().strip_prefix("group: "))
        .expect("ci.yml has a concurrency group");
    assert!(group.contains(&format!("{test} && '-release'")), "{group}");
    let (_, jobs) = ci.split_once("\njobs:\n").unwrap();
    let changes = code(jobs, "changes");
    assert!(
        changes.contains(
            "RELEASE_COMMIT: ${{ github.event_name == 'push' && github.ref == 'refs/heads/main' && startsWith(github.event.head_commit.message, 'chore(release)') }}"
        ),
        "{changes}"
    );
    assert!(changes.contains(
        "RELEASE_INPUT: ${{ github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/main' && inputs.release }}"
    ));
    assert!(
        !ci.contains("head_commit.message }}"),
        "the message reaches no step"
    );
    for output in ["release", "client-profile", "server-package"] {
        assert!(
            changes.contains(&format!(
                "{output}: ${{{{ steps.scope.outputs.{output} }}}}"
            )),
            "{output}"
        );
    }
    assert!(
        changes.contains("if [ \"$CLIENT_PROFILES\" = on ]; then client_profile=$GITHUB_SHA; fi")
    );
    assert!(changes.contains("if [ \"$SERVER_PACKAGES\" = on ]; then server_package=on; fi"));
    assert!(changes.contains(
        "if [ \"$packages\" = true ] && { [ \"$RELEASE_COMMIT\" = true ] || [ \"$RELEASE_INPUT\" = true ]; }; then"
    ));

    let packages = code(jobs, "packages");
    assert!(
        packages.contains("needs: [changes, client-profile]"),
        "{packages}"
    );
    assert!(packages.contains(
        "if: ${{ !cancelled() && needs.changes.outputs.packages == 'true' && (needs.changes.outputs.client-profile == '' || needs.client-profile.result == 'success') }}"
    ), "{packages}");
    assert!(packages.contains("release: ${{ needs.changes.outputs.release == 'true' }}"));
    assert!(packages.contains("client-profile: ${{ needs.changes.outputs.client-profile }}"));
}

/// The rest of a version commit's release path in `ci.yml`: the profiles
/// trained beside the tests where a switch allows, taken by a job that
/// compiles nothing with the token that reads the draft, and the server
/// package built there while its switch is on.
#[test]
fn a_version_commit_trains_beside_the_tests_and_builds_the_server_package() {
    let ci = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml"),
    )
    .unwrap();
    let (_, jobs) = ci.split_once("\njobs:\n").unwrap();
    let pgo = code(jobs, "pgo");
    assert!(pgo.contains("needs: changes\n"), "beside the tests: {pgo}");
    assert!(pgo.contains("if: needs.changes.outputs.client-profile != ''"));
    assert!(
        pgo.contains(
            "runs-on: ${{ matrix.trainer && fromJSON(matrix.trainer) || 'ubuntu-24.04' }}"
        )
    );
    assert!(!pgo.contains("contents: write") && !pgo.contains("secrets."));
    for step in steps(&pgo) {
        assert!(
            step.starts_with("if: matrix.trainer\n"),
            "a row that does not train does nothing: {step}"
        );
    }
    assert!(pgo.contains(
        "cargo tools pgo client --target \"$PACKAGE_TARGET\" --save \"$RUNNER_TEMP/client-profile\""
    ));
    assert!(pgo.contains("name: client-profile-${{ matrix.target }}"));

    let tools = code(jobs, "release-tools");
    assert!(tools.contains("if: needs.changes.outputs.client-profile != ''"));
    assert!(tools.contains("cargo build --locked -q -p baylee-tools --profile tools"));
    assert!(!tools.contains("contents: write") && !tools.contains("secrets."));

    let collect = code(jobs, "client-profile");
    assert!(
        collect.contains("needs: [changes, pgo, release-tools]"),
        "{collect}"
    );
    assert!(collect.contains(
        "if: ${{ !cancelled() && needs.changes.outputs.client-profile != '' && needs.pgo.result == 'success' && needs.release-tools.result == 'success' }}"
    ), "{collect}");
    assert!(collect.contains("contents: write"));
    for compiles in [
        "cargo ",
        "rust-toolchain",
        "rust-cache",
        "actions/checkout",
        "secrets.",
    ] {
        assert!(
            !collect.contains(compiles),
            "{compiles} in client-profile: {collect}"
        );
    }
    assert!(collect.contains(
        "\"$RUNNER_TEMP/tools/baylee-tools\" --root \"$GITHUB_WORKSPACE\" release profiles-await client-profile \"$GITHUB_SHA\""
    ));
    assert!(
        collect.contains("pattern: client-profile-*") && collect.contains("name: client-profile\n")
    );

    // The server's parts are built there too, while the switch is on.
    for job in ["server-build", "server-package"] {
        let block = code(jobs, job);
        assert!(
            block.contains("if: needs.changes.outputs.server-package == 'on'"),
            "{block}"
        );
        // A failed part cancels the others (no `continue-on-error`, which
        // would undo `fail-fast`); `verify-run` passes over that failure for
        // the client release (`only_the_server_package_failed`).
        assert!(!block.contains("continue-on-error"), "{block}");
        assert!(!block.contains("secrets.") && !block.contains("contents: write"));
    }
    let build = code(jobs, "server-build");
    assert!(build.contains(&format!(
        "vars.SERVER_RELEASE_RUNNER == 'self-hosted' && github.ref == 'refs/heads/main' && (github.event_name == 'push' || github.event_name == 'workflow_dispatch') && fromJSON('[\"self-hosted\",\"Linux\",\"X64\",\"{SERVER_RUNNER}\"]') || 'ubuntu-22.04'"
    )), "{build}");
    assert!(
        build.contains(&format!("part: [{}]", SERVER_PARTS.join(", "))),
        "{build}"
    );
    assert!(build.contains("name: server-build (${{ matrix.part }})"));
    assert!(build.contains("fail-fast: true"), "{build}");
    let pack = code(jobs, "server-package");
    assert!(pack.contains("needs: [changes, server-build]"));
    assert!(pack.contains(
        "\"$packer\" selftest server/package --tag \"v$version\" --commit \"$GITHUB_SHA\""
    ));
}

/// A tag builds nothing: `version` proves the version commit's release run
/// (with the client profiles while the switch is on) and hands it on as the
/// run every row promotes from, each x86-64 row making its compatibility
/// archive beside the others, the profiles and their records copied from
/// that run; one `sign` waits for no separate legacy job.
#[test]
fn a_tag_promotes_its_version_commits_run_and_builds_nothing() {
    let release = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/release.yml"),
    )
    .unwrap();
    let (_, jobs) = release.split_once("\njobs:\n").unwrap();
    let version = code(jobs, "version");
    for line in [
        "run=$(cargo tools release resolve --release --profiled)",
        "run=$(cargo tools release resolve --release)",
        "run=$(cargo tools release resolve)",
        "echo \"ci-run=$run\" >> \"$GITHUB_OUTPUT\"",
    ] {
        assert!(version.contains(line), "{line}: {version}");
    }
    assert!(
        version
            .contains("if [ \"$SERVER_PACKAGES\" = on ] && [ \"$GITHUB_REF_TYPE\" = tag ]; then")
    );
    let build = code(jobs, "build");
    for line in [
        "source-run: ${{ needs.version.outputs.ci-run }}",
        "release: ${{ github.ref_type == 'tag' }}",
        "legacy: true",
    ] {
        assert!(build.contains(line), "{line}: {build}");
    }
    assert!(
        !build.contains("client-profile: "),
        "a promotion builds from no profile"
    );
    // The profiles (about 300 MB) are copied beside the rows, for the notes.
    assert!(build.contains("needs: version\n"), "{build}");
    let notes = code(jobs, "notes");
    assert!(notes.contains("needs: [version, build, sign, client-profile, mobile-input]"));
    assert!(
        notes.contains("if: ${{ !cancelled() && !failure() }}"),
        "{notes}"
    );
    assert!(!jobs.contains("\n  legacy-archives:\n") && !jobs.contains("\n  server-build:\n"));
    let sign = code(jobs, "sign");
    assert!(sign.contains("needs: [version, build, signer]\n"), "{sign}");

    // The profiles are copied without a write token, from the run proven
    // there once more; only `mobile-input`, while the mobile switch is on,
    // reads the draft with one.
    let profile = code(jobs, "client-profile");
    assert!(!profile.contains("contents: write"), "{profile}");
    let proven = profile
        .find("cargo tools release verify-run --release --profiled \"$SOURCE_RUN\"")
        .expect("client-profile proves its source run");
    assert!(proven < profile.find("run-id:").unwrap(), "{profile}");
    let mobile = code(jobs, "mobile-input");
    assert!(
        mobile.contains("if: needs.version.outputs.mobile == 'on'"),
        "{mobile}"
    );
    assert!(mobile.contains("contents: write"), "{mobile}");
    for compiles in ["cargo ", "rust-toolchain", "actions/checkout"] {
        assert!(!mobile.contains(compiles), "{compiles} in mobile-input");
    }
    assert!(version.contains(
        "if [ \"$MOBILE_RELEASE\" = on ]; then echo \"mobile=on\" >> \"$GITHUB_OUTPUT\"; fi"
    ));
    assert_eq!(
        profile
            .matches("run-id: ${{ needs.version.outputs.ci-run }}")
            .count(),
        2,
        "the profiles and the records come from the proven run: {profile}"
    );
    assert!(
        profile.contains("name: client-profile\n") && profile.contains("pattern: profile-build-*")
    );
    assert!(profile.contains("name: profile-build-source"));

    // The promotion: every row proves the run, takes `dist` packages and its
    // engine component, checked.
    let packages = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/client-packages.yml"),
    )
    .unwrap();
    let package = packages.split_once(FIRST_PACKAGE_JOB).unwrap().1;
    for line in [
        "cargo tools release verify-run --release \"$SOURCE_RUN\"",
        "cargo tools release verify out \"$PACKAGE_VERSION\" \"$PACKAGE_NAME\" \"$SOURCE_RUN\" \"$PACKAGE_PROFILE\"",
        "name: client-engine-component-${{ env.PACKAGE_NAME }}\n          path: target/engine-component\n",
        "cargo tools release verify-component target/engine-component \"$PACKAGE_NAME\"",
    ] {
        assert!(package.contains(line), "{line}");
    }
    assert!(packages.contains(
        "cargo tools release legacy-archives out legacy \"$PACKAGE_VERSION\" \"$SOURCE_RUN\" \"$PACKAGE_NAME\""
    ));
    assert!(packages.contains("SOURCE_RUN: ${{ inputs.source-run || github.run_id }}"));
}

/// One usage line of `release --help`: its command words and how many
/// arguments follow them, at least and at most.
fn usages() -> Vec<(Vec<&'static str>, usize, usize)> {
    super::HELP
        .lines()
        .filter(|line| {
            line.starts_with("  ") && line.chars().nth(2).is_some_and(|c| c.is_ascii_lowercase())
        })
        .map(|line| {
            let usage = line.trim_start().split("  ").next().unwrap();
            let words: Vec<&str> = usage.split_whitespace().collect();
            let command: Vec<&str> = words
                .iter()
                .copied()
                .take_while(|w| {
                    w.chars().all(|c| c.is_ascii_lowercase() || c == '-') && !w.starts_with("--")
                })
                .collect();
            let (mut least, mut most) = (0, 0);
            for word in &words[command.len()..] {
                if word.starts_with("--") || word.starts_with("[--") {
                } else if word.starts_with('[') {
                    most += 1;
                } else if word.ends_with("...") {
                    least += 1;
                    most = usize::MAX;
                } else {
                    least += 1;
                    most += 1;
                }
            }
            (command, least, most)
        })
        .collect()
}

/// Every `cargo tools release …` a workflow or action runs, as its words:
/// a quoted argument one word, flags dropped, up to a redirection or the end
/// of a command substitution.
fn release_calls() -> Vec<(String, Vec<String>)> {
    let github = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github");
    let mut files: Vec<_> = fs::read_dir(github.join("workflows"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    for action in fs::read_dir(github.join("actions")).unwrap() {
        files.push(action.unwrap().path().join("action.yml"));
    }
    let mut calls = Vec::new();
    for file in files.into_iter().filter(|f| f.is_file()) {
        for line in fs::read_to_string(&file).unwrap().lines() {
            let Some((_, rest)) = line.split_once("cargo tools release ") else {
                continue;
            };
            let (mut words, mut word, mut quoted) = (Vec::new(), String::new(), false);
            for c in rest.chars() {
                match c {
                    '"' => quoted = !quoted,
                    ' ' | ')' | '>' | '|' | ';' if !quoted => {
                        if !word.is_empty() {
                            words.push(std::mem::take(&mut word));
                        }
                        if c != ' ' {
                            break;
                        }
                    }
                    c => word.push(c),
                }
            }
            if !word.is_empty() {
                words.push(word);
            }
            words.retain(|w| !w.starts_with("--"));
            calls.push((format!("{}: {line}", file.display()), words));
        }
    }
    calls
}

/// Every call of `cargo tools release` in the workflows and actions names a
/// command `release --help` documents, with as many arguments as it takes:
/// `write` gaining its profile once left the package action calling it with
/// three, which would have failed every row at its manifest.
#[test]
fn every_workflow_calls_release_commands_as_they_are_written() {
    let usages = usages();
    let calls = release_calls();
    assert!(calls.len() > 20, "{calls:?}");
    for (place, words) in calls {
        let (command, least, most) = usages
            .iter()
            .filter(|(command, _, _)| {
                command.len() <= words.len() && command.iter().zip(&words).all(|(a, b)| a == b)
            })
            .max_by_key(|(command, _, _)| command.len())
            .unwrap_or_else(|| panic!("no such release command: {place}"));
        let given = words.len() - command.len();
        assert!(
            (*least..=*most).contains(&given),
            "{place}: {given} arguments, `{}` takes {least} to {most}",
            command.join(" ")
        );
    }
}

/// No release carries an Intel Mac package from 0.4.4 (owner, 19.12.2026),
/// and no workflow builds, starts or names one. An Intel client installed
/// before it finds no archive and shows the release's notes, the one text of
/// ours it can still show, so they say it before anything about installing.
#[test]
fn intel_macs_have_no_package_and_the_notes_say_so() {
    assert!(!TARGETS.iter().any(|(t, _)| *t == "x86_64-apple-darwin"));
    assert!(files::names("0.4.4-beta.o1", "x86_64-apple-darwin").is_err());
    let github = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github");
    let read = |file: &str| fs::read_to_string(github.join(file)).unwrap();
    for file in [
        "workflows/client-packages.yml",
        "workflows/release.yml",
        "workflows/ci.yml",
        "actions/package-client/action.yml",
    ] {
        let text = read(file);
        for word in ["x86_64-apple-darwin", "rosetta", "-x86_64.dmg"] {
            assert!(!text.contains(word), "{file} names {word}");
        }
    }
    let release = read("workflows/release.yml");
    let said = release
        .find("**Intel Macs are no longer supported.**")
        .expect("the notes say that Intel Macs are no longer supported");
    assert!(said < release.find("**Install:**").unwrap());
}

/// A re-run of the failed jobs leaves the earlier attempt's artifact beside
/// the new one under its name (0.4.0's run 49514617940 had two
/// `profile-build-x86_64-unknown-linux-gnu`), and the recovery the docs give
/// is that re-run: the newest is the one a download takes and the one that
/// counts; two that cannot be told apart stay refused.
#[test]
fn after_a_rerun_the_newest_artifact_of_a_name_counts() {
    let with_ids = |extra: Vec<Value>| -> Vec<Value> {
        let mut artifacts: Vec<Value> = release_artifacts()
            .into_iter()
            .enumerate()
            .map(|(id, mut a)| {
                a["id"] = json!(id + 100);
                a
            })
            .collect();
        artifacts.extend(extra);
        artifacts
    };
    let profiled = Evidence::Release { profiled: true };
    let name = "profile-build-x86_64-unknown-linux-gnu";
    // The earlier attempt's, expired or not, beside a newer one.
    for older_expired in [false, true] {
        let artifacts = with_ids(vec![
            json!({"name": name, "id": 1, "expired": older_expired}),
        ]);
        verify_as(profiled, &release_jobs(), &artifacts).unwrap();
    }
    // A newer one that expired is no fallback to the older.
    let artifacts = with_ids(vec![json!({"name": name, "id": 9_999, "expired": true})]);
    assert!(verify_as(profiled, &release_jobs(), &artifacts).is_err());
    // Two of one id cannot be told apart.
    let mut artifacts = with_ids(Vec::new());
    let twin = artifacts
        .iter()
        .find(|a| a["name"] == name)
        .unwrap()
        .clone();
    artifacts.push(twin);
    assert!(verify_as(profiled, &release_jobs(), &artifacts).is_err());
}

/// Every package cache a leg reads has a writer. An unprofiled release row's
/// `-release` key is written by its own renderer (or `all`) leg on a version
/// commit and read by its engine half; a profiled row saves none and reads
/// main's `package-check` key, as `package` always does, which every main
/// push writes and which holds the `cargo tools` and `check-client` builds
/// those legs run. A release key read where none is written would leave the
/// packing and engine legs of the profiled and away rows cold.
#[test]
fn every_package_cache_read_has_a_writer() {
    let packages = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/client-packages.yml"),
    )
    .unwrap();
    let (build, package) = packages.split_once(FIRST_PACKAGE_JOB).unwrap();
    let keys = |text: &str| -> Vec<String> {
        text.lines()
            .filter_map(|l| l.trim().strip_prefix("shared-key: "))
            .map(str::to_owned)
            .collect()
    };
    let saves = |text: &str| -> Vec<String> {
        text.lines()
            .filter_map(|l| l.trim().strip_prefix("save-if: "))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(
        keys(build),
        [
            "desktop-dist-${{ matrix.os }}-${{ env.PACKAGE_NAME }}${{ runner.environment == 'self-hosted' && '-vm' || '' }}${{ inputs.release && !matrix.profile && '-release' || '' }}"
        ]
    );
    assert_eq!(
        saves(build),
        [
            "${{ github.event_name == 'push' && github.ref == 'refs/heads/main' && env.HALF != 'engine' && !(inputs.release && matrix.profile) }}"
        ]
    );
    assert_eq!(
        keys(package),
        ["desktop-dist-${{ matrix.os }}-${{ env.PACKAGE_NAME }}"]
    );
    assert_eq!(saves(package), ["false"]);
}

/// A version commit's run that failed only in its server package still
/// serves the tag's client release, which a failed server package must not
/// hold back; any other failure, or a cancelled run, does not, and the tag's
/// server check refuses it all the same.
#[test]
fn a_failed_server_package_alone_holds_no_client_release_back() {
    let failed_run = || {
        let mut run = run();
        run["conclusion"] = json!("failure");
        run
    };
    let with_server = |part_conclusion: &str| -> Vec<Value> {
        let mut jobs = release_jobs();
        for part in SERVER_PARTS {
            jobs.push(leg(
                &format!("server-build ({part})"),
                "cancelled",
                &["ubuntu-22.04"],
            ));
        }
        let last = jobs.len() - 1;
        jobs[last]["conclusion"] = json!(part_conclusion);
        jobs.push(leg("server-package", "skipped", &["ubuntu-24.04"]));
        jobs
    };
    let check = |run: Value, jobs: &[Value], evidence: Evidence| {
        let mut artifacts = release_artifacts();
        artifacts.push(json!({"name": "server-package", "expired": false}));
        artifacts.push(json!({"name": "server-packer", "expired": false}));
        verify_run_for(
            "123",
            &identity(),
            &mut api(vec![
                run,
                json!({"jobs": jobs}),
                json!({"artifacts": artifacts}),
            ]),
            evidence,
        )
    };
    let profiled = Evidence::Release { profiled: true };
    check(failed_run(), &with_server("failure"), profiled).unwrap();
    check(failed_run(), &with_server("failure"), Evidence::Promotion).unwrap();
    assert!(check(failed_run(), &with_server("failure"), Evidence::Server).is_err());
    // Any other job that did not pass is no server package's.
    let mut jobs = with_server("failure");
    jobs.push(leg("web-feedback-extra", "failure", &["ubuntu-24.04"]));
    assert!(check(failed_run(), &jobs, profiled).is_err());
    let mut jobs = with_server("failure");
    jobs.push(leg(
        "server-build (elsewhere)",
        "failure",
        &["ubuntu-22.04"],
    ));
    assert!(check(failed_run(), &jobs, profiled).is_err());
    // A cancelled run is not a failed server package.
    let mut cancelled = run();
    cancelled["conclusion"] = json!("cancelled");
    assert!(check(cancelled, &with_server("failure"), profiled).is_err());
}
