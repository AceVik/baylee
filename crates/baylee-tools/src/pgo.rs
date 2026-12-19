//! `cargo tools pgo`: a profile-guided build by hand.
//!
//! The steps are `baylee_pgo`'s. `engine-server` builds the engine server from
//! a profile of the checkout as it stands and proves it against the plain build,
//! the steps a deploy runs. `baylee-train --model <export>` does the same for
//! the trained AI's training binaries, `eval4` and `convert4`, on a fixed
//! collection that needs no GPU ([`training`]). `client` builds the client
//! from a profile made here, on this machine's screen and GPU ([`train`]), and
//! stops without a binary when a step fails or the profile did not reach what
//! ships. Both print where the binaries are. For a release, `client --publish` uploads the training profile
//! and `client ship` builds and checks the binaries on the release runner.
//! `BAYLEE_PGO_WARM_DIR` keeps the client's instrumented build from one
//! training to the next (`baylee_pgo`'s `warm`); `client --instrument` builds
//! only that, for `train`.
//!
//! `LLVM_PROFDATA` names the tool where the toolchain has no `llvm-tools`.

mod compare;
mod train;
mod training;

/// The draft release that holds the client's profiles.
const PROFILES: &str = "client-profiles";

/// A client profile's name in the draft and in a run's artifacts: its target
/// and the commit it was trained at.
pub(crate) fn profile_name(triple: &str, commit: &str) -> String {
    format!("client-{triple}-{commit}.profdata")
}

use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result, bail, ensure};
use baylee_pgo::{ClientBuild, ClientPlan, EngineArtifact, Failure, Plan, TrainingPlan};

pub fn run(root: &Path, args: &[String]) -> Result<()> {
    let target = root.join("target");
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["engine-server"] | ["engine-server", "all"] => {
            engine_server(root, &target, &EngineArtifact::ALL)
        }
        ["engine-server", variant] => {
            let artifact = EngineArtifact::named(variant).context("unknown engine variant")?;
            engine_server(root, &target, &[artifact])
        }
        ["client", ref rest @ ..] => client_command(root, &target, rest),
        ["baylee-train", ref rest @ ..] => baylee_train(root, &target, rest),
        ["compare", plain, profiled, ref rest @ ..] => {
            let rounds = rest.first().and_then(|rounds| rounds.parse().ok());
            compare::run(
                root,
                Path::new(plain),
                Path::new(profiled),
                rounds.unwrap_or(4),
            )
        }
        ["train", binary, ref rest @ ..] => {
            let work = target.join("pgo-profiles/client");
            fs::create_dir_all(work.join("raw"))?;
            let only = rest.first().and_then(|scene| scene.parse().ok());
            train::scenes(
                root,
                Path::new(binary),
                &work.join("raw"),
                &work.join("scenes"),
                only,
            )
        }
        _ => bail!(
            "usage: cargo tools pgo engine-server [all|standard|standard-loops|tower] | baylee-train --model <export> [--catalog-superset | --catalog-drift] | client [--target <triple>] [--publish | --save <dir> | --instrument | ship <profile>] | train <client> [scene] | compare <plain> <profiled> [rounds]"
        ),
    }
}

/// What `client …` asks for: the target (this machine's unless named), and
/// the whole local build, publication of a profile, or shipping from one.
#[derive(Debug, PartialEq, Eq)]
struct ClientArgs<'a> {
    triple: Option<&'a str>,
    publish: bool,
    save: Option<&'a str>,
    ship: Option<&'a str>,
    instrument: bool,
}

fn client_args<'a>(args: &[&'a str]) -> Result<ClientArgs<'a>> {
    let mut parsed = ClientArgs {
        triple: None,
        publish: false,
        save: None,
        ship: None,
        instrument: false,
    };
    let mut args = args.iter().copied();
    while let Some(arg) = args.next() {
        match arg {
            "--publish" if !parsed.publish => parsed.publish = true,
            "--instrument" if !parsed.instrument => parsed.instrument = true,
            "--target" if parsed.triple.is_none() => {
                parsed.triple = Some(args.next().context("--target names a triple")?);
            }
            "--save" if parsed.save.is_none() => {
                parsed.save = Some(args.next().context("--save names a directory")?);
            }
            "ship" if parsed.ship.is_none() => {
                parsed.ship = Some(args.next().context("ship names a profile")?);
            }
            other => bail!("cargo tools pgo client: unexpected {other:?}"),
        }
    }
    ensure!(
        [
            parsed.publish,
            parsed.save.is_some(),
            parsed.ship.is_some(),
            parsed.instrument
        ]
        .into_iter()
        .filter(|asked| *asked)
        .count()
            <= 1,
        "ship builds from a profile, --publish uploads one it made, --save keeps it \
         and --instrument only builds what trains"
    );
    Ok(parsed)
}

fn client_command(root: &Path, target: &Path, args: &[&str]) -> Result<()> {
    let args = client_args(args)?;
    let triple = match args.triple {
        Some(triple) => triple.to_owned(),
        None => host()?,
    };
    // A row builds for its own target, which on an arm Mac can be the Intel
    // one: `ship` runs nothing it builds, the whole run does.
    if let Some(profile) = args.ship {
        ship(root, target, Path::new(profile), &triple)
    } else {
        can_run(&host()?, &triple)?;
        let hand = match (args.publish, args.save, args.instrument) {
            (true, _, _) => Hand::Publish,
            (false, Some(dir), _) => Hand::Save(Path::new(dir)),
            (false, None, true) => Hand::Instrument,
            (false, None, false) => Hand::Build,
        };
        client(root, target, &triple, hand)
    }
}

/// Training runs the client it builds, so the target has to be one this
/// machine runs: its own, or on an Apple silicon Mac the Intel one, through
/// Rosetta 2. Rosetta changes how fast the instructions run and not which
/// branches they take, and the counts are branches and calls.
fn can_run(host: &str, triple: &str) -> Result<()> {
    if host == triple {
        return Ok(());
    }
    ensure!(
        host == "aarch64-apple-darwin" && triple == "x86_64-apple-darwin",
        "this {host} machine cannot run a {triple} client, so it cannot train one"
    );
    let rosetta = Command::new("/usr/bin/arch")
        .args(["-x86_64", "/usr/bin/true"])
        .status()
        .is_ok_and(|status| status.success());
    ensure!(
        rosetta,
        "an Intel client trains under Rosetta 2, which this Mac lacks \
         (`softwareupdate --install-rosetta`)"
    );
    Ok(())
}

fn cargo() -> PathBuf {
    std::env::var_os("CARGO")
        .unwrap_or_else(|| OsString::from("cargo"))
        .into()
}

fn rustc() -> OsString {
    std::env::var_os("RUSTC").unwrap_or_else(|| OsString::from("rustc"))
}

fn profdata() -> Result<PathBuf> {
    Ok(match std::env::var_os("LLVM_PROFDATA") {
        Some(tool) => tool.into(),
        None => baylee_pgo::profdata(&rustc())?,
    })
}

fn engine_server(root: &Path, target: &Path, artifacts: &[EngineArtifact]) -> Result<()> {
    let plan = Plan {
        cargo: cargo(),
        profdata: profdata()?,
        wrapper: std::env::current_exe().context("the running program")?,
        root: root.to_owned(),
        work: target.join("pgo-profiles/by-hand"),
        targets: target.join("pgo"),
        plain: target.to_owned(),
        profile: "release".to_owned(),
        ship: Vec::new(),
    };
    for &artifact in artifacts {
        let built = plan.for_artifact(artifact).build()?;
        println!("{}: {}", artifact.name(), built.display());
    }
    Ok(())
}

/// Builds `eval4` and `convert4` from a profile of [`training`]'s workload and
/// proves them against plain builds of their own. Prints each binary's figures,
/// the proof's times and the directory of the binaries, which holds
/// [`training::RECORD`] and the ONNX Runtime's libraries beside them.
fn baylee_train(root: &Path, target: &Path, args: &[&str]) -> Result<()> {
    let args = training::args(args)?;
    let workload = training::Workload::new(root, &args)?;
    let plan = TrainingPlan {
        cargo: cargo(),
        profdata: profdata()?,
        wrapper: std::env::current_exe().context("the running program")?,
        root: root.to_owned(),
        work: target.join("pgo-profiles/baylee-train"),
        targets: target.join("pgo-baylee-train"),
        profile: "selfplay".to_owned(),
    };
    let runs = plan.work.join("workload");
    let mut proof = None;
    let built = plan.build(
        |instrumented| {
            workload
                .train(instrumented, &runs.join("train"))
                .map_err(|why| Failure(format!("the training: {why:#}")))
        },
        |plain, profiled| {
            let proven = workload
                .prove(plain, profiled, &runs.join("proof"))
                .map_err(|why| Failure(format!("the proof: {why:#}")))?;
            proof = Some(proven);
            Ok(())
        },
    )?;
    let proof = proof.context("the build proved nothing")?;
    training::report(&built, &proof);
    training::record(&workload, &built, &proof, &rustc_verbose()?)?;
    println!("{}", built.binaries.display());
    Ok(())
}

/// Where this machine keeps the client's instrumented build between trainings
/// (`docs/releasing.md` §"The training's kept build"): unset or empty, nowhere.
const WARM_DIR: &str = "BAYLEE_PGO_WARM_DIR";

fn client_plan(root: &Path, target: &Path, triple: &str) -> Result<ClientPlan> {
    Ok(ClientPlan {
        cargo: cargo(),
        profdata: profdata()?,
        wrapper: std::env::current_exe().context("the running program")?,
        root: root.to_owned(),
        work: target.join("pgo-profiles/client"),
        targets: target.join("pgo-client"),
        profile: "dist".to_owned(),
        triple: triple.to_owned(),
        warm: warm_dir(std::env::var_os(WARM_DIR))?,
    })
}

/// [`WARM_DIR`]'s value: an absolute path, since cargo, the wrapper and the
/// training each start somewhere else.
fn warm_dir(value: Option<OsString>) -> Result<Option<PathBuf>> {
    let Some(value) = value.filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let dir = PathBuf::from(value);
    ensure!(
        dir.is_absolute(),
        "{WARM_DIR} names {}, and it has to be an absolute path",
        dir.display()
    );
    Ok(Some(dir))
}

/// What becomes of a trained client profile.
#[derive(Clone, Copy)]
enum Hand<'a> {
    /// Nothing: the whole local build from it.
    Build,
    /// The draft `client-profiles`, for the version commit's run to take.
    Publish,
    /// A directory, under the name the draft would give it: how a CI job
    /// that trains (`ci.yml`, `pgo (<target>)`) hands it on as an artifact,
    /// with no write token on the machine that trained.
    Save(&'a Path),
    /// No training at all: the instrumented client alone, for `pgo train`.
    Instrument,
}

fn client(root: &Path, target: &Path, triple: &str, hand: Hand<'_>) -> Result<()> {
    let plan = client_plan(root, target, triple)?;
    let commit = match hand {
        Hand::Publish | Hand::Save(_) => Some(clean_commit(root)?),
        Hand::Build | Hand::Instrument => None,
    };
    let started = Instant::now();
    let instrumented = plan.instrument()?;
    for evicted in instrumented.evicted() {
        println!("removed the kept build {}", evicted.display());
    }
    println!(
        "built the instrumented client in {} ({})",
        minutes(started.elapsed()),
        instrumented.kept().map_or_else(
            || "cold".to_owned(),
            |kept| format!("kept in {}", kept.display())
        )
    );
    if matches!(hand, Hand::Instrument) {
        println!("{}", instrumented.client.display());
        return Ok(());
    }
    let started = Instant::now();
    train::scenes(
        root,
        &instrumented.client,
        &instrumented.raw,
        &plan.work.join("scenes"),
        None,
    )
    .map_err(|why| Failure(format!("the training: {why:#}")))?;
    println!("played the scenes in {}", minutes(started.elapsed()));
    let profile = plan.merge(&instrumented)?;
    drop(instrumented);
    if let Some(commit) = commit {
        let (functions, crates) = plan.profile_counts(&profile)?;
        let crates: Vec<_> = crates
            .iter()
            .map(|counts| format!("{} in {}", counts.functions, counts.name))
            .collect();
        println!(
            "trained {functions} functions, including {}",
            crates.join(", ")
        );
        ensure!(
            clean_commit(root)? == commit,
            "the checkout changed during training"
        );
        if let Hand::Save(dir) = hand {
            let dir = root.join(dir);
            fs::create_dir_all(&dir)?;
            let named = dir.join(profile_name(&plan.triple, &commit));
            fs::copy(&profile, &named)?;
            println!("saved {}", named.display());
        } else {
            upload(&plan, &profile, &commit)?;
        }
    } else {
        // The whole local build. A release does this step on its row instead
        // (`ship`), which is why `--publish` and `--save` stop at the counts.
        report(&plan.ship(&profile, &plan.targets.join("profiled"))?);
    }
    Ok(())
}

/// A duration as a person reads a build's: minutes and seconds.
fn minutes(took: Duration) -> String {
    let seconds = took.as_secs();
    format!("{} min {:02} s", seconds / 60, seconds % 60)
}

/// Builds what ships from a profile, and stands it where `cargo build-client`
/// would have: `target/<triple>/dist`, which `cargo tools package client` reads.
/// It is built in a directory of its own because a used one, a release row's
/// warm cache, would keep code the profile never reached.
///
/// Beside the binaries it writes what they were built from: the profile's name
/// and SHA-256 and this compiler (`release::profile::RECORD`), for the release
/// notes' section on rebuilding them.
fn ship(root: &Path, target: &Path, profile: &Path, triple: &str) -> Result<()> {
    let plan = client_plan(root, target, triple)?;
    let place = target.join(&plan.triple).join(&plan.profile);
    let profiled = target.join("pgo-client/profiled");
    // A release's engine is built apart from the renderer, with the key this
    // job was given: beside it (`release engine-prepare`) or in a job of its
    // own (`release handoff`). The package's `release check-engine` starts
    // the two together, so a renderer that does not match its engine stops
    // the row there.
    let prepared_engine = std::env::var_os("BAYLEE_RELEASE_ENGINE_KEY").is_some();
    let built = if prepared_engine {
        plan.ship_renderer(profile, &profiled)?
    } else {
        plan.ship(profile, &profiled)?
    };
    report(&built);
    stand_binaries(&built.binaries, &place, !prepared_engine)?;
    crate::release::profile::record(profile, &plan.triple, "", &rustc_verbose()?, &place)?;
    println!("{}", place.display());
    Ok(())
}

/// Copies what a package takes: the desktop binaries and their symbols.
fn stand_binaries(from: &Path, to: &Path, copy_engine: bool) -> Result<()> {
    fs::create_dir_all(to)?;
    for name in ["baylee-client", "baylee-launch", "baylee-seat"]
        .into_iter()
        .chain(copy_engine.then_some("baylee-engine-local"))
    {
        let binary = format!("{name}{}", std::env::consts::EXE_SUFFIX);
        fs::copy(from.join(&binary), to.join(&binary))
            .with_context(|| format!("standing {binary} in {}", to.display()))?;
    }
    let pdb = from.join("baylee_client.pdb");
    if pdb.is_file() {
        fs::copy(&pdb, to.join("baylee_client.pdb"))?;
    }
    let dsym = from.join("baylee-client.dSYM");
    if dsym.is_dir() {
        let kept = to.join("baylee-client.dSYM");
        let _ = fs::remove_dir_all(&kept);
        copy_tree(&fs::canonicalize(&dsym)?, &kept)?;
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let place = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &place)?;
        } else {
            fs::copy(entry.path(), place)?;
        }
    }
    Ok(())
}

/// The commit a profile will belong to. A changed file would make it a profile
/// of something no commit holds, so this is asked before the long build.
fn clean_commit(root: &Path) -> Result<String> {
    let git = |args: &[&str]| -> Result<String> {
        let output = Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .context("asking git")?;
        ensure!(
            output.status.success(),
            "git {} failed: {}",
            args[0],
            output.status
        );
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    };
    if !git(&["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
        bail!("a profile belongs to a commit: this checkout has changes");
    }
    git(&["rev-parse", "HEAD"])
}

/// Hands the profile to the release: an asset of the draft `client-profiles`,
/// named by target and commit. A draft, because the site and the updater read
/// the published list; only the job that fetches it may see a draft.
fn upload(plan: &ClientPlan, profile: &Path, commit: &str) -> Result<()> {
    let named = plan.work.join(profile_name(&plan.triple, commit));
    fs::copy(profile, &named)?;
    let gh = |args: &[&str]| {
        Command::new("gh")
            .args(args)
            .current_dir(&plan.root)
            .status()
            .context("running gh")
    };
    if !gh(&["release", "view", PROFILES])?.success() {
        let made = gh(&[
            "release",
            "create",
            PROFILES,
            "--draft",
            "--title",
            "Client profiles",
            "--notes",
            "Profiles for the client, one per target and commit (docs/releasing.md).",
        ])?;
        if !made.success() {
            bail!("the draft {PROFILES} could not be made");
        }
    }
    let path = named.to_string_lossy();
    if !gh(&["release", "upload", PROFILES, &path, "--clobber"])?.success() {
        bail!("the profile could not be uploaded");
    }
    println!("uploaded {path}");
    Ok(())
}

fn report(built: &ClientBuild) {
    println!(
        "{} functions, {} without counts",
        built.functions, built.unmatched
    );
    for counts in &built.crates {
        println!(
            "  {}: {} functions, {} without counts",
            counts.name, counts.functions, counts.unmatched
        );
    }
    println!("{}", built.binaries.display());
}

/// What `rustc -vV` says of the compiler the builds here use.
fn rustc_verbose() -> Result<String> {
    let output = Command::new(rustc())
        .arg("-vV")
        .output()
        .context("asking rustc")?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The triple this machine builds for: the one its training can run.
fn host() -> Result<String> {
    rustc_verbose()?
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(str::to_owned)
        .context("rustc names no host")
}

#[cfg(test)]
mod tests {
    use std::{ffi::OsString, path::PathBuf};

    use super::{ClientArgs, can_run, client_args, minutes, warm_dir};

    #[test]
    fn the_client_takes_a_target_and_either_publish_or_ship() {
        let parsed = |args: &[&'static str]| client_args(args).map_err(|why| why.to_string());
        assert_eq!(
            parsed(&[]),
            Ok(ClientArgs {
                triple: None,
                publish: false,
                save: None,
                ship: None,
                instrument: false
            })
        );
        assert_eq!(
            parsed(&["--target", "x86_64-apple-darwin", "--publish"]),
            Ok(ClientArgs {
                triple: Some("x86_64-apple-darwin"),
                publish: true,
                save: None,
                ship: None,
                instrument: false
            })
        );
        // The release row's call, and the order it was written in before.
        assert_eq!(
            parsed(&["ship", "p.profdata", "--target", "x86_64-apple-darwin"]),
            Ok(ClientArgs {
                triple: Some("x86_64-apple-darwin"),
                publish: false,
                save: None,
                ship: Some("p.profdata"),
                instrument: false
            })
        );
        assert_eq!(parsed(&["ship", "p.profdata"]).unwrap().triple, None);
        // The instrumented client alone, for `pgo train` and for timing it.
        assert_eq!(
            parsed(&["--instrument", "--target", "x86_64-unknown-linux-gnu"]),
            Ok(ClientArgs {
                triple: Some("x86_64-unknown-linux-gnu"),
                publish: false,
                save: None,
                ship: None,
                instrument: true
            })
        );
        // A CI job that trains keeps the profile for its artifact.
        assert_eq!(
            parsed(&["--target", "x86_64-pc-windows-msvc", "--save", "out"]),
            Ok(ClientArgs {
                triple: Some("x86_64-pc-windows-msvc"),
                publish: false,
                save: Some("out"),
                ship: None,
                instrument: false
            })
        );
        for wrong in [
            &["ship"][..],
            &["--target"],
            &["--publish", "ship", "p.profdata"],
            &["--publish", "--save", "out"],
            &["--save", "out", "ship", "p.profdata"],
            &["--save"],
            &["--target", "a", "--target", "b"],
            &["--instrument", "--save", "out"],
            &["--instrument", "--publish"],
            &["--instrument", "ship", "p.profdata"],
            &["--instrument", "--instrument"],
            &["--publsh"],
        ] {
            assert!(parsed(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn only_this_machine_or_rosetta_runs_what_training_builds() {
        assert!(can_run("x86_64-pc-windows-msvc", "x86_64-pc-windows-msvc").is_ok());
        for (host, triple) in [
            ("aarch64-apple-darwin", "x86_64-unknown-linux-gnu"),
            ("x86_64-apple-darwin", "aarch64-apple-darwin"),
            ("x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"),
        ] {
            let error = can_run(host, triple).unwrap_err().to_string();
            assert!(error.contains("cannot train one"), "{error}");
        }
    }

    /// Unset or empty keeps nothing, as before; a relative path would mean
    /// another directory to cargo, the wrapper and the training each.
    #[test]
    fn the_kept_build_is_an_absolute_directory_or_none() {
        assert_eq!(warm_dir(None).unwrap(), None);
        assert_eq!(warm_dir(Some(OsString::new())).unwrap(), None);
        let absolute = std::env::temp_dir().join("baylee-pgo");
        assert_eq!(
            warm_dir(Some(absolute.clone().into_os_string())).unwrap(),
            Some(absolute)
        );
        let error = warm_dir(Some(PathBuf::from("warm").into_os_string()))
            .unwrap_err()
            .to_string();
        assert!(error.contains("absolute"), "{error}");
    }

    #[test]
    fn a_build_time_reads_in_minutes_and_seconds() {
        use std::time::Duration;
        assert_eq!(minutes(Duration::from_secs(0)), "0 min 00 s");
        assert_eq!(minutes(Duration::from_millis(1_998_700)), "33 min 18 s");
    }
}
