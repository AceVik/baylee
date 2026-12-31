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
};

use anyhow::{Context as _, Result, bail, ensure};
use baylee_pgo::{
    ClientBuild, ClientPlan, EngineArtifact, Failure, Plan, SHIPPED_PROGRAMS, TrainingPlan,
};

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
            "usage: cargo tools pgo engine-server [all|standard|standard-loops|tower] | baylee-train --model <export> [--catalog-superset | --catalog-drift] | client [--target <triple>] [--publish | --save <dir> | ship <profile>] | train <client> [scene] | compare <plain> <profiled> [rounds]"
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
}

fn client_args<'a>(args: &[&'a str]) -> Result<ClientArgs<'a>> {
    let mut parsed = ClientArgs {
        triple: None,
        publish: false,
        save: None,
        ship: None,
    };
    let mut args = args.iter().copied();
    while let Some(arg) = args.next() {
        match arg {
            "--publish" if !parsed.publish => parsed.publish = true,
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
        [parsed.publish, parsed.save.is_some(), parsed.ship.is_some()]
            .into_iter()
            .filter(|asked| *asked)
            .count()
            <= 1,
        "ship builds from a profile, --publish uploads one it made and --save keeps it"
    );
    Ok(parsed)
}

fn client_command(root: &Path, target: &Path, args: &[&str]) -> Result<()> {
    let args = client_args(args)?;
    let triple = match args.triple {
        Some(triple) => triple.to_owned(),
        None => host()?,
    };
    // `ship` runs nothing it builds, so it takes any target; the whole run
    // trains the client it builds.
    if let Some(profile) = args.ship {
        ship(root, target, Path::new(profile), &triple)
    } else {
        can_run(&host()?, &triple)?;
        let hand = match (args.publish, args.save) {
            (true, _) => Hand::Publish,
            (false, Some(dir)) => Hand::Save(Path::new(dir)),
            (false, None) => Hand::Build,
        };
        client(root, target, &triple, hand)
    }
}

/// Training runs the client it builds, so the target has to be one this
/// machine runs: its own.
fn can_run(host: &str, triple: &str) -> Result<()> {
    ensure!(
        host == triple,
        "this {host} machine cannot run a {triple} client, so it cannot train one"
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
    })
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
}

fn client(root: &Path, target: &Path, triple: &str, hand: Hand<'_>) -> Result<()> {
    let plan = client_plan(root, target, triple)?;
    let train = |client: &Path, raw: &Path| {
        train::scenes(root, client, raw, &plan.work.join("scenes"), None)
            .map_err(|why| Failure(format!("the training: {why:#}")))
    };
    if matches!(hand, Hand::Build) {
        report(&plan.build(train)?);
    } else {
        let commit = clean_commit(root)?;
        let profile = plan.train(train)?;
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
    }
    Ok(())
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
    for name in SHIPPED_PROGRAMS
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
    use super::{ClientArgs, can_run, client_args};
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn the_client_takes_a_target_and_either_publish_or_ship() {
        let parsed = |args: &[&'static str]| client_args(args).map_err(|why| why.to_string());
        assert_eq!(
            parsed(&[]),
            Ok(ClientArgs {
                triple: None,
                publish: false,
                save: None,
                ship: None
            })
        );
        assert_eq!(
            parsed(&["--target", "aarch64-apple-darwin", "--publish"]),
            Ok(ClientArgs {
                triple: Some("aarch64-apple-darwin"),
                publish: true,
                save: None,
                ship: None
            })
        );
        // The release row's call, and the order it was written in before.
        assert_eq!(
            parsed(&["ship", "p.profdata", "--target", "aarch64-apple-darwin"]),
            Ok(ClientArgs {
                triple: Some("aarch64-apple-darwin"),
                publish: false,
                save: None,
                ship: Some("p.profdata")
            })
        );
        assert_eq!(parsed(&["ship", "p.profdata"]).unwrap().triple, None);
        // A CI job that trains keeps the profile for its artifact.
        assert_eq!(
            parsed(&["--target", "x86_64-pc-windows-msvc", "--save", "out"]),
            Ok(ClientArgs {
                triple: Some("x86_64-pc-windows-msvc"),
                publish: false,
                save: Some("out"),
                ship: None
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
            &["--publsh"],
        ] {
            assert!(parsed(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn only_this_machine_runs_what_training_builds() {
        assert!(can_run("x86_64-pc-windows-msvc", "x86_64-pc-windows-msvc").is_ok());
        for (host, triple) in [
            ("aarch64-apple-darwin", "x86_64-unknown-linux-gnu"),
            ("aarch64-apple-darwin", "x86_64-apple-darwin"),
            ("x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"),
        ] {
            let error = can_run(host, triple).unwrap_err().to_string();
            assert!(error.contains("cannot train one"), "{error}");
        }
    }

    /// The libraries under the desktop client by name, each with its features and
    /// the libraries it stands on, as Cargo resolves the build that trains
    /// (`harness`) or the one that ships.
    fn resolved(harness: bool) -> BTreeMap<String, (String, BTreeSet<String>)> {
        let mut tree = std::process::Command::new(env!("CARGO"));
        tree.args(["tree", "--locked", "--workspace", "-e", "normal"])
            .args(["--prefix", "depth", "--format", "|{p}|{f}"])
            .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        if harness {
            tree.args(["--features", "dev-control"]);
        }
        let out = tree.output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let mut all = BTreeMap::<String, (String, BTreeSet<String>)>::new();
        let mut above: Vec<String> = Vec::new();
        for line in String::from_utf8(out.stdout).unwrap().lines() {
            let mut parts = line.splitn(3, '|');
            let (Some(depth), Some(package), Some(features)) =
                (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let name = package.split(" (").next().unwrap().to_owned();
            above.truncate(depth.parse().unwrap());
            if let Some(upper) = above.last() {
                all.get_mut(upper).unwrap().1.insert(name.clone());
            }
            let features = features.trim_end_matches(" (*)").to_owned();
            all.entry(name.clone()).or_default().0 = features;
            above.push(name);
        }
        all
    }

    /// What the harness switches on renames a crate and every library above it.
    /// One the wrapper does not pin loses all its counts in the build that ships,
    /// and the whole's share hides it until the next one comes on top (0.6.0:
    /// `baylee-quick` took the account and the seat with it).
    #[test]
    fn every_library_the_harness_renames_is_pinned() {
        let (ships, trains) = (resolved(false), resolved(true));
        let client = ships
            .keys()
            .find(|name| name.starts_with("baylee-client v"))
            .unwrap();
        let mut under = BTreeSet::new();
        let mut next = vec![client];
        while let Some(name) = next.pop() {
            if under.insert(name) {
                next.extend(&ships[name].1);
            }
        }
        let mut renamed: BTreeSet<&String> = under
            .iter()
            .copied()
            .filter(|name| trains[*name].0 != ships[*name].0)
            .collect();
        assert!(renamed.contains(client), "the harness is a feature of it");
        loop {
            let above: Vec<&String> = under
                .iter()
                .copied()
                .filter(|name| !renamed.contains(name))
                .filter(|name| trains[*name].1.iter().any(|below| renamed.contains(below)))
                .collect();
            if above.is_empty() {
                break;
            }
            renamed.extend(above);
        }
        let renamed: Vec<String> = renamed
            .iter()
            .map(|name| name.split(' ').next().unwrap().replace('-', "_"))
            .collect();
        assert_eq!(renamed, baylee_pgo::PINNED_CRATES);
    }
}
