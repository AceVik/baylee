//! Reuse a signed, previously released local engine on an exact input match.
use anyhow::{Context, Result, ensure};
use baylee_update::sign::{Verifier, VerifyingKey, trusted_keys};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Read, Seek, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub(super) const KEY: &str = "BAYLEE_RELEASE_ENGINE_KEY";
const PACKAGE: &str = "baylee-engine-local";
const MANIFEST: &str = "engine.json";
const MAX_ENGINE: u64 = 512 * 1024 * 1024;

pub(super) fn check_pair(root: &Path, target: &str, version: &str) -> Result<()> {
    super::artifacts::names(version, target)?;
    let base = root.join(format!("target/package/baylee-client-{version}-{target}"));
    let runtime = if target.ends_with("-apple-darwin") {
        base.join("Baylee.app/Contents/MacOS/baylee-runtime")
    } else if target.ends_with("-windows-msvc") {
        base.join("baylee-runtime.exe")
    } else {
        base.join("baylee-runtime")
    };
    ensure!(
        Command::new(runtime)
            .arg("--check-local-engine")
            .status()
            .context("starting the packaged renderer")?
            .success(),
        "the packaged renderer and engine could not agree"
    );
    Ok(())
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Component<'a> {
    target: &'a str,
    inputs: &'a str,
}

impl Component<'_> {
    fn name(&self) -> String {
        format!("{PACKAGE}-{}-{}.zip", self.target, self.inputs)
    }

    fn program(&self) -> &'static str {
        if self.target.ends_with("-windows-msvc") {
            "baylee-engine-local.exe"
        } else {
            PACKAGE
        }
    }
}

pub(super) fn prepare(root: &Path, target: &str) -> Result<()> {
    let inputs = input_key(root, target)?;
    let component = Component {
        target,
        inputs: &inputs,
    };
    let bin = dist(root, target).join(component.program());
    fs::create_dir_all(bin.parent().context("missing engine output directory")?)?;
    if let Err(why) = reuse(root, &component, &bin) {
        eprintln!("local engine cache miss: {why:#}");
        ensure!(
            Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
                .args([
                    "build",
                    "--locked",
                    "--workspace",
                    "--bin",
                    PACKAGE,
                    "--profile",
                    "dist",
                    "--target",
                    target
                ])
                .current_dir(root)
                .env_remove("GH_TOKEN")
                .env(KEY, &inputs)
                .env("BAYLEE_RELEASE_BUILD", "1")
                .stdout(Stdio::null())
                .status()?
                .success(),
            "building the local engine failed"
        );
        ensure!(bin.is_file(), "the dist engine was not built");
    }
    println!("{KEY}={inputs}");
    Ok(())
}

/// `engine-key TARGET`: the key an engine built here will carry. A release
/// row's engine half prints it before it builds and hands it on as the
/// artifact `engine-key-<target>`, for the row's renderer, built in another
/// job, to be built with (`client-packages.yml`). It names this machine's
/// compiler and environment, so only the engine's own job can say it.
pub(super) fn key(root: &Path, target: &str) -> Result<()> {
    println!("{KEY}={}", input_key(root, target)?);
    Ok(())
}

/// How often a waiting half looks: two requests (the run's jobs, then the
/// artifact), so four to six halves waiting at once stay far below the
/// `GITHUB_TOKEN`'s 1,000 requests an hour.
const POLL: std::time::Duration = std::time::Duration::from_secs(30);
/// The longest a half waits for the other, in looks: six hours, GitHub's
/// limit for a job on its own runners, so the job's own timeout ends a wait
/// first.
const WAIT_POLLS: u32 = 6 * 60 * 2;
/// Looks in a row that GitHub may fail to answer (a 5xx, a timeout, a
/// secondary rate limit) before the wait gives up: ten minutes.
const UNANSWERED_POLLS: u32 = 20;

/// `engine-key --await TARGET`: the key this run's engine half of the row
/// handed on (`engine-key-<target>`), waited for and printed as `key` would.
/// The renderer half starts beside the engine half rather than after it,
/// and compiles with the key once it is there.
pub(super) fn await_key(target: &str) -> Result<()> {
    let zip = await_engine_half(target, &format!("engine-key-{target}"))?;
    println!("{KEY}={}", key_in(&zip)?);
    Ok(())
}

/// This run's artifact `name`, which the engine half of `target`'s row
/// uploads (`client-packages.yml`, job `build (<target>, engine)`), as
/// GitHub serves it: a zip. Waits while that half has not finished; a half
/// that finished without the artifact, as a failed one does, ends the wait
/// at once.
///
/// The artifact is the one that half uploaded in the attempt this run's
/// jobs now show (`look_at`): an earlier attempt's stays listed, and after
/// "Re-run all jobs" on another compiler it would be another engine.
pub(super) fn await_engine_half(target: &str, name: &str) -> Result<Vec<u8>> {
    ensure!(
        super::policy::TARGETS
            .iter()
            .any(|(known, _)| known == &target),
        "unsupported engine target"
    );
    let repository = env::var("GITHUB_REPOSITORY").context("GITHUB_REPOSITORY")?;
    let run = env::var("GITHUB_RUN_ID").context("GITHUB_RUN_ID")?;
    ensure!(
        !run.is_empty() && run.bytes().all(|b| b.is_ascii_digit()),
        "invalid run ID"
    );
    let half = format!("build ({target}, engine)");
    let look = || -> Result<Look<Vec<u8>>> {
        // The jobs before the artifacts: a half seen completed has uploaded
        // whatever it uploads by the time the artifacts are listed.
        let jobs = super::policy::pages(
            &mut super::policy::gh,
            &format!("repos/{repository}/actions/runs/{run}/jobs"),
            "jobs",
        )?;
        let artifacts = super::policy::gh(&format!(
            "repos/{repository}/actions/runs/{run}/artifacts?name={name}"
        ))?;
        Ok(match look_at(&jobs, &artifacts, &half, name)? {
            Look::Found(id) => Look::Found(capture(Command::new("gh").args([
                "api",
                &format!("repos/{repository}/actions/artifacts/{id}/zip"),
            ]))?),
            Look::Waiting => Look::Waiting,
            Look::Ended(why) => Look::Ended(why),
        })
    };
    wait(look, || std::thread::sleep(POLL))
}

/// What one look at the run found.
#[derive(Debug, PartialEq, Eq)]
enum Look<T> {
    Found(T),
    Waiting,
    /// The half finished without the artifact: why, in words.
    Ended(String),
}

/// Looks until `look` finds the artifact or the half ended without it,
/// pausing between looks. A look GitHub fails to answer is tried again;
/// only `UNANSWERED_POLLS` of them in a row, or `WAIT_POLLS` looks, end the
/// wait with an error.
fn wait<T>(mut look: impl FnMut() -> Result<Look<T>>, mut pause: impl FnMut()) -> Result<T> {
    let mut unanswered = 0;
    for _ in 0..WAIT_POLLS {
        match look() {
            Ok(Look::Found(found)) => return Ok(found),
            Ok(Look::Ended(why)) => anyhow::bail!(why),
            Ok(Look::Waiting) => unanswered = 0,
            Err(error) => {
                unanswered += 1;
                if unanswered >= UNANSWERED_POLLS {
                    return Err(error.context(format!(
                        "GitHub did not answer {UNANSWERED_POLLS} looks in a row"
                    )));
                }
                eprintln!("looking for the engine half failed, looking again: {error:#}");
            }
        }
        pause();
    }
    anyhow::bail!(
        "the engine half handed nothing on in {} hours",
        WAIT_POLLS / 120
    )
}

/// One look at the run's jobs and its artifacts named `name`: the artifact
/// the engine half `half` uploaded in the attempt the jobs show, the newest
/// created since that job started. "Re-run all jobs" starts the half anew,
/// so the earlier attempt's artifact, still listed, is older than it;
/// "Re-run failed jobs" keeps a half that succeeded, with its start and its
/// artifact.
fn look_at(
    jobs: &[serde_json::Value],
    artifacts: &serde_json::Value,
    half: &str,
    name: &str,
) -> Result<Look<u64>> {
    let time = |item: &serde_json::Value, field: &str| {
        time::OffsetDateTime::parse(
            item[field].as_str()?,
            &time::format_description::well_known::Rfc3339,
        )
        .ok()
    };
    let job = jobs
        .iter()
        .find(|job| job["name"].as_str().is_some_and(|n| n.ends_with(half)))
        .with_context(|| format!("no job {half} in this run"))?;
    let since = time(job, "started_at")
        .or_else(|| time(job, "created_at"))
        .with_context(|| format!("{half} has no start"))?;
    let fresh = artifacts["artifacts"]
        .as_array()
        .context("missing artifacts list in GitHub response")?
        .iter()
        .filter(|a| a["name"].as_str() == Some(name) && a["expired"].as_bool() == Some(false))
        .filter_map(|a| Some((time(a, "created_at")?, a["id"].as_u64()?)))
        .filter(|(created, _)| *created >= since)
        .max_by_key(|(created, _)| *created);
    Ok(match fresh {
        Some((_, id)) => Look::Found(id),
        None if job["status"] == "completed" => Look::Ended(format!(
            "{half} ended ({}) without {name}",
            job["conclusion"].as_str().unwrap_or("no conclusion")
        )),
        None => Look::Waiting,
    })
}
/// The key in an `engine-key-<target>` artifact: one file, `key`, with the
/// line `engine-key` printed.
fn key_in(zip: &[u8]) -> Result<String> {
    let mut archive = zip::ZipArchive::new(io::Cursor::new(zip))?;
    ensure!(archive.len() == 1, "an engine key artifact holds one file");
    let mut text = String::new();
    archive
        .by_name("key")
        .context("no key in the engine key artifact")?
        .take(1024)
        .read_to_string(&mut text)?;
    let key = text
        .trim_end()
        .strip_prefix(&format!("{KEY}="))
        .context("not an engine key")?;
    ensure!(
        key.len() == 64
            && key
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "invalid engine key"
    );
    Ok(key.to_owned())
}

pub(super) fn component(root: &Path, target: &str, out: &Path) -> Result<()> {
    let inputs = input_key(root, target)?;
    ensure!(
        env::var(KEY).as_deref() == Ok(inputs.as_str()),
        "engine inputs changed during the build"
    );
    component_from_prepared(root, target, out, &inputs)
}

pub(super) fn component_from_prepared(
    root: &Path,
    target: &str,
    out: &Path,
    inputs: &str,
) -> Result<()> {
    ensure!(
        inputs.len() == 64
            && inputs
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "invalid engine input key"
    );
    let component = Component { target, inputs };
    let mut engine = fs::File::open(dist(root, target).join(component.program()))?;
    fs::create_dir_all(out)?;
    let archive = fs::File::create(out.join(component.name()))?;
    pack(&component, archive, &mut engine)
}

/// `verify-component DIR TARGET PACKAGES VERSION`: what a tag promotes from
/// the version commit's run (`client-engine-component-<target>`) is one
/// component of this target, named by the key its descriptor names, holding
/// the descriptor and one engine and nothing else, and that engine is the
/// one the row's promoted package (`PACKAGES`, at `VERSION`) ships: the same
/// bytes on Linux and Windows; on macOS, where packing re-signs the engine
/// ad hoc (`package.rs`, `mac_bundle`) and so changes its bytes, both carry
/// the component's key, which the build compiles into the engine
/// (`baylee-local-link`'s `RELEASE_ENGINE_KEY`). It is signed afterwards
/// with the packages, and a later release reuses it only on an exact key
/// match (`reuse`).
pub(super) fn verify_component(
    dir: &Path,
    target: &str,
    packages: &Path,
    version: &str,
) -> Result<()> {
    let files: Vec<_> = fs::read_dir(dir)?.collect::<io::Result<_>>()?;
    ensure!(
        files.len() == 1 && files[0].file_type()?.is_file(),
        "{} must hold one engine component and nothing else",
        dir.display()
    );
    let name = files[0].file_name().to_string_lossy().into_owned();
    let inputs = name
        .strip_prefix(&format!("{PACKAGE}-{target}-"))
        .and_then(|rest| rest.strip_suffix(".zip"))
        .with_context(|| format!("{name} is no {target} engine component"))?;
    let component = Component { target, inputs };
    ensure!(
        inputs.len() == 64
            && inputs
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "{name} names no engine key"
    );
    let archive = fs::File::open(files[0].path())?;
    ensure!(
        archive.metadata()?.len() <= MAX_ENGINE,
        "oversized engine component"
    );
    let mut archive = zip::ZipArchive::new(archive)?;
    ensure!(archive.len() == 2, "unexpected engine component contents");
    let mut descriptor = Vec::new();
    archive
        .by_name(MANIFEST)?
        .take(1024)
        .read_to_end(&mut descriptor)?;
    let kept: Component<'_> = serde_json::from_slice(&descriptor)?;
    ensure!(kept == component, "{name} names other inputs inside");
    let mut engine = archive.by_name(component.program())?;
    ensure!(
        engine.is_file() && (1..=MAX_ENGINE).contains(&engine.size()),
        "invalid local engine binary in {name}"
    );
    let mut built = Vec::new();
    engine.by_ref().take(MAX_ENGINE).read_to_end(&mut built)?;
    let shipped = packaged_engine(packages, target, version, component.program())?;
    if target.ends_with("-apple-darwin") {
        let carries = |bytes: &[u8]| {
            bytes
                .windows(inputs.len())
                .any(|window| window == inputs.as_bytes())
        };
        ensure!(
            carries(&built) && carries(&shipped),
            "{name} and the {target} package's engine do not both carry its key"
        );
    } else {
        ensure!(
            Sha256::digest(&built) == Sha256::digest(&shipped),
            "{name} is not the engine the {target} package ships"
        );
    }
    Ok(())
}

/// The one `program` (the local engine) in the row's package archive under
/// `packages`, whatever folder of the archive holds it.
fn packaged_engine(packages: &Path, target: &str, version: &str, program: &str) -> Result<Vec<u8>> {
    let archive = packages.join(super::artifacts::names(version, target)?.archive);
    let file =
        fs::File::open(&archive).with_context(|| format!("reading {}", archive.display()))?;
    let named = |path: &str| path.rsplit('/').next() == Some(program);
    let mut found: Vec<Vec<u8>> = Vec::new();
    if archive.extension().is_some_and(|e| e == "zip") {
        let mut zip = zip::ZipArchive::new(file)?;
        for index in 0..zip.len() {
            let mut entry = zip.by_index(index)?;
            if entry.is_file() && named(entry.name()?.as_ref()) {
                let mut bytes = Vec::new();
                entry
                    .by_ref()
                    .take(MAX_ENGINE + 1)
                    .read_to_end(&mut bytes)?;
                found.push(bytes);
            }
        }
    } else {
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));
        for entry in tar.entries()? {
            let mut entry = entry?;
            let path = entry.path()?.to_string_lossy().into_owned();
            if entry.header().entry_type().is_file() && named(&path) {
                let mut bytes = Vec::new();
                entry
                    .by_ref()
                    .take(MAX_ENGINE + 1)
                    .read_to_end(&mut bytes)?;
                found.push(bytes);
            }
        }
    }
    ensure!(
        found.len() == 1,
        "{} holds {} engines, not one",
        archive.display(),
        found.len()
    );
    let engine = found.remove(0);
    ensure!(
        (1..=MAX_ENGINE).contains(&(engine.len() as u64)),
        "the packaged engine is empty or oversized"
    );
    Ok(engine)
}

fn pack(component: &Component<'_>, file: fs::File, engine: &mut impl Read) -> Result<()> {
    let mut archive = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    archive.start_file(MANIFEST, options)?;
    archive.write_all(&serde_json::to_vec(&component)?)?;
    archive.start_file(component.program(), options.unix_permissions(0o755))?;
    io::copy(engine, &mut archive)?;
    archive.finish()?;
    Ok(())
}

pub(super) fn dist(root: &Path, target: &str) -> PathBuf {
    let cargo_target =
        env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), |dir| root.join(dir));
    cargo_target.join(target).join("dist")
}

fn input_key(root: &Path, target: &str) -> Result<String> {
    ensure!(
        super::policy::TARGETS
            .iter()
            .any(|(name, _)| name == &target),
        "unsupported engine target"
    );
    let git = || {
        let mut git = Command::new("git");
        git.current_dir(root);
        git
    };
    let dirty = capture(git().args(["status", "--porcelain", "--untracked-files=normal"]))?;
    ensure!(dirty.is_empty(), "engine reuse needs a clean checkout");
    let mut hash = Sha256::new();
    feed(&mut hash, b"baylee desktop dist engine v2");
    feed(&mut hash, target.as_bytes());
    feed(
        &mut hash,
        &capture(Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into())).arg("-vV"))?,
    );
    feed(
        &mut hash,
        &capture(Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into())).arg("-V"))?,
    );
    if target.ends_with("-apple-darwin") {
        feed(
            &mut hash,
            &capture(Command::new("xcrun").args(["--sdk", "macosx", "--show-sdk-build-version"]))?,
        );
    }
    for (name, value) in env::vars_os().collect::<std::collections::BTreeMap<_, _>>() {
        let label = name.to_string_lossy();
        if (label.starts_with("CARGO_TARGET_") && label != "CARGO_TARGET_DIR")
            || label.starts_with("CARGO_PROFILE_")
            || matches!(
                label.as_ref(),
                "RUSTFLAGS"
                    | "CARGO_ENCODED_RUSTFLAGS"
                    | "RUSTC_WRAPPER"
                    | "RUSTC_WORKSPACE_WRAPPER"
                    | "CC"
                    | "CXX"
                    | "CFLAGS"
                    | "CXXFLAGS"
                    | "AR"
                    | "SDKROOT"
                    | "MACOSX_DEPLOYMENT_TARGET"
                    | "ImageOS"
                    | "ImageVersion"
                    | "VCToolsVersion"
            )
        {
            feed(&mut hash, name.as_encoded_bytes());
            feed(&mut hash, value.as_encoded_bytes());
        }
    }
    let tree = capture(git().args(["ls-tree", "-rz", "HEAD"]))?;
    for entry in tree
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
    {
        let tab = entry
            .iter()
            .position(|byte| *byte == b'\t')
            .context("invalid git tree entry")?;
        let path = &entry[tab + 1..];
        if engine_input(path) {
            feed(&mut hash, entry);
        }
    }
    workspace_inputs(root, &mut hash)?;
    Ok(super::artifacts::hex(&hash.finalize()))
}

/// The renderer's crates. No engine links them
/// (`renderer_crates_are_outside_the_engine`), so their sources and assets
/// never decide whether an engine is reused; their manifests still do.
const RENDERER_CRATES: [&str; 3] = ["baylee-client", "baylee-client-table", "baylee-client-kit"];

fn engine_input(path: &[u8]) -> bool {
    // Keep manifests, shared crates and out-of-crate engine assets. Exclude
    // the renderer and the generated publication outputs that change every
    // release even when the engine's inputs stay the same.
    let renderer = RENDERER_CRATES.iter().any(|name| {
        path.strip_prefix(format!("crates/{name}/").as_bytes())
            .is_some_and(|rest| rest.starts_with(b"src/") || rest.starts_with(b"assets/"))
    });
    !(renderer
        || path.starts_with(b"web/site/data/sets/set-") && path.ends_with(b".json")
        || matches!(
            path,
            b"Cargo.toml"
                | b"Cargo.lock"
                | b"docs/api/feedback.openapi.yaml"
                | b"docs/api/gateway-admin.openapi.yaml"
                | b"docs/api/gateway.asyncapi.yaml"
                | b"docs/api/gateway.openapi.yaml"
                | b"web/site/data/sets.json"
        ))
}

fn feed(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_le_bytes());
    hash.update(bytes);
}

fn workspace_inputs(root: &Path, hash: &mut Sha256) -> Result<()> {
    let mut manifest: toml::Table = toml::from_str(&fs::read_to_string(root.join("Cargo.toml"))?)
        .context("reading workspace Cargo.toml")?;
    let package = manifest
        .get_mut("workspace")
        .and_then(|v| v.get_mut("package"))
        .and_then(toml::Value::as_table_mut)
        .context("Cargo workspace package")?;
    let stable = toml::Value::String("0.0.0".into());
    let version = package
        .insert("version".into(), stable.clone())
        .context("Cargo workspace version")?;
    feed(hash, toml::to_string(&manifest)?.as_bytes());
    let mut lock: toml::Table = toml::from_str(&fs::read_to_string(root.join("Cargo.lock"))?)
        .context("reading workspace Cargo.lock")?;
    let locked = lock
        .get_mut("package")
        .and_then(toml::Value::as_array_mut)
        .context("Cargo lockfile packages")?;
    for package in locked {
        let package = package.as_table_mut().context("Cargo lockfile package")?;
        if !package.contains_key("source") && package.get("version") == Some(&version) {
            package.insert("version".into(), stable.clone());
        }
    }
    feed(hash, toml::to_string(&lock)?.as_bytes());
    Ok(())
}

fn reuse(root: &Path, component: &Component<'_>, bin: &Path) -> Result<()> {
    let repository = env::var("GITHUB_REPOSITORY")?;
    let name = component.name();
    let signature = format!("{name}.sig");
    let mut gh = Command::new("gh");
    gh.current_dir(root);
    let releases: serde_json::Value = serde_json::from_slice(&capture(gh.args([
        "release",
        "list",
        "-R",
        &repository,
        "--exclude-drafts",
        // Twice the twelve client releases searched before 0.4.2: each tag now
        // also has its server package's release (`server/v…`), skipped below.
        "--limit",
        "24",
        "--json",
        "tagName",
    ]))?)?;
    let directory = tempfile::tempdir()?;
    for release in releases.as_array().context("invalid release list")? {
        let tag = release["tagName"].as_str().context("missing release tag")?;
        if !tag.starts_with('v') {
            continue;
        }
        let mut gh = Command::new("gh");
        let release: serde_json::Value =
            serde_json::from_slice(&capture(gh.current_dir(root).args([
                "release",
                "view",
                "-R",
                &repository,
                "--json",
                "assets",
                "--",
                tag,
            ]))?)?;
        let assets = release["assets"]
            .as_array()
            .context("invalid release assets")?;
        if ![&name, &signature].iter().all(|file| {
            assets
                .iter()
                .any(|asset| asset["name"].as_str() == Some(file.as_str()))
        }) {
            continue;
        }
        ensure!(
            Command::new("gh")
                .current_dir(root)
                .args([
                    "release",
                    "download",
                    "-R",
                    &repository,
                    "--pattern",
                    &name,
                    "--pattern",
                    &signature,
                    "--dir",
                ])
                .arg(directory.path())
                .args(["--", tag])
                .stdout(Stdio::null())
                .status()?
                .success(),
            "engine component download failed"
        );
        extract(
            component,
            &directory.path().join(&name),
            &directory.path().join(&signature),
            bin,
            &trusted_keys(),
        )?;
        eprintln!("using the verified local engine from {tag}");
        return Ok(());
    }
    anyhow::bail!("no released engine with these inputs");
}

fn extract(
    component: &Component<'_>,
    archive: &Path,
    signature: &Path,
    bin: &Path,
    keys: &[VerifyingKey],
) -> Result<()> {
    let mut archive = fs::File::open(archive)?;
    ensure!(
        archive.metadata()?.len() <= MAX_ENGINE,
        "oversized engine component"
    );
    let mut sig = Vec::new();
    fs::File::open(signature)?.take(128).read_to_end(&mut sig)?;
    let mut verifier = Verifier::new(&sig, keys);
    let mut chunk = vec![0; 65_536];
    loop {
        let read = archive.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        verifier.update(&chunk[..read]);
    }
    verifier.finish().1?;
    archive.rewind()?;
    let mut archive = zip::ZipArchive::new(archive)?;
    ensure!(archive.len() == 2, "unexpected engine component contents");
    let mut descriptor = Vec::new();
    archive
        .by_name(MANIFEST)?
        .take(1024)
        .read_to_end(&mut descriptor)?;
    let kept: Component<'_> = serde_json::from_slice(&descriptor)?;
    ensure!(
        &kept == component,
        "engine component names different inputs"
    );
    let mut engine = archive.by_name(component.program())?;
    ensure!(
        engine.is_file() && (1..=MAX_ENGINE).contains(&engine.size()),
        "invalid local engine binary"
    );
    let mut file =
        tempfile::NamedTempFile::new_in(bin.parent().context("missing engine directory")?)?;
    let size = engine.size();
    ensure!(
        io::copy(
            &mut engine.by_ref().take(MAX_ENGINE + 1),
            file.as_file_mut()
        )? == size,
        "the local engine was truncated"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        file.as_file()
            .set_permissions(fs::Permissions::from_mode(0o755))?;
    }
    file.persist(bin)?;
    Ok(())
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;

fn capture(command: &mut Command) -> Result<Vec<u8>> {
    let output = command
        .output()
        .with_context(|| format!("Running {}", Path::new(command.get_program()).display()))?;
    ensure!(
        output.status.success(),
        "{} failed: {}",
        Path::new(command.get_program()).display(),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(output.stdout)
}
