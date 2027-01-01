//! `baylee-server-package`: the release pipeline's half of the server
//! package ([`crate::package`], `docs/releasing.md` §"The server package").
//!
//! ```text
//! baylee-server-package part <part> <out> --commit <c>
//! baylee-server-package pack <parts> <out> --version <v> --commit <c>
//! baylee-server-package build <out> --version <v> --commit <c>
//! baylee-server-package selftest <dir> --tag <t> --commit <c>
//! baylee-server-package sign <dir> --tag <t> --commit <c>
//! baylee-server-package verify <dir> --tag <t> --commit <c> --keys <file>
//! baylee-server-package key [--out <file>]
//! baylee-server-package quick|staging-key …      a staging machine's (`quick.rs`)
//! ```
//!
//! - `part`, in a checkout of `<c>`, clean: builds one part of what
//!   `baylee-deploy stage` builds on the server, in the same steps
//!   (`deploy/build.rs`): `programs` (the server's, the Tower's and
//!   Adventure's), `engine-<variant>` (one profiled engine and its profile)
//!   or `trees` (the browser client and the feedback UI). It checks that the
//!   checkout stayed `<c>` and clean, so every program's stamp names it,
//!   built clean, and writes the part, its compiler and its commit into
//!   `<out>`. No secret is near it.
//! - `pack`: the package (archive and unsigned manifest) from the parts
//!   under `<parts>`, each program, profile and tree once, all of `<c>`, all
//!   by one compiler.
//! - `build`: every part on this machine, then `pack`.
//! - `selftest`: signs `<dir>`'s manifest with a key made for the moment and
//!   runs a deploy's whole check on the package, so a dry run tests the
//!   format end to end without the real key.
//! - `sign`: the same check without a signature (the commit, the tag, the
//!   archive, every program), then a signature by every key the repository
//!   lists (`scripts/server/server-release-keys`), whose seeds are in
//!   `BAYLEE_SERVER_SIGNING_KEY`, one a line. A secret that lacks one fails
//!   the release rather than every deploy. A seed is never printed.
//! - `verify`: a deploy's whole check by hand, against a key file.
//! - `key`: makes the server release key, the seed only into `<file>`
//!   (default `~/.config/baylee-release/server-signing.key`, 0600, never
//!   overwritten), and prints the public half.
//!
//! The program is also cargo's rustc wrapper during the profile-guided
//! build (its `main` calls `baylee_pgo::wrap_rustc` first).
use crate::deploy::build::{Build, RELEASE, WORLD_BINARIES, copy_tree};
use crate::package::{self, Built, Expect, Names, Package, Refused};
use crate::sh::{Run, Stop, log, out_quiet};
use ed25519_dalek::{SigningKey, VerifyingKey};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const TAG: &str = "baylee-server-package";
/// The environment variable the signing seed comes in.
const SEED: &str = "BAYLEE_SERVER_SIGNING_KEY";

fn say(msg: &str) {
    log(TAG, msg);
}

pub(crate) fn fail(msg: &str) -> Stop {
    eprintln!("{TAG}: {msg}");
    Stop(1)
}

/// `baylee-server-package <command>`; the exit status.
pub fn main(args: &[String]) -> i32 {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match words.as_slice() {
        ["build", out, rest @ ..] => options(rest, &["--version", "--commit"])
            .and_then(|o| build(Path::new(out), &o[0], &o[1])),
        ["part", name, out, rest @ ..] => {
            options(rest, &["--commit"]).and_then(|o| part(name, Path::new(out), &o[0]))
        }
        ["pack", parts, out, rest @ ..] => options(rest, &["--version", "--commit"])
            .and_then(|o| pack(Path::new(parts), Path::new(out), &o[0], &o[1])),
        ["selftest", dir, rest @ ..] => options(rest, &["--tag", "--commit"])
            .and_then(|o| selftest(Path::new(dir), &o[0], &o[1])),
        ["sign", dir, rest @ ..] => {
            options(rest, &["--tag", "--commit"]).and_then(|o| sign(Path::new(dir), &o[0], &o[1]))
        }
        ["verify", dir, rest @ ..] => options(rest, &["--tag", "--commit", "--keys"])
            .and_then(|o| verify_by_hand(Path::new(dir), &o[0], &o[1], Path::new(&o[2]))),
        ["key"] => default_key_path().and_then(|path| key(&path)),
        ["key", "--out", path] => key(Path::new(path)),
        ["quick", out, rest @ ..] => options(rest, &["--commit", "--key"])
            .and_then(|o| crate::quick::quick(Path::new(out), &o[0], Path::new(&o[1]))),
        ["staging-key", path] => crate::quick::staging_key(Path::new(path)),
        _ => Err(fail(
            "usage: baylee-server-package part <part> <out> --commit <c> | pack <parts> <out> --version <v> --commit <c> | build <out> --version <v> --commit <c> | selftest|sign <dir> --tag <t> --commit <c> | verify <dir> --tag <t> --commit <c> --keys <file> | key [--out <file>] | quick <out> --commit <c> --key <file> | staging-key <file>",
        )),
    };
    match result {
        Ok(()) => 0,
        Err(Stop(code)) => code,
    }
}

/// Exactly these `--name value` pairs, in any order, each once.
fn options(rest: &[&str], names: &[&str]) -> Run<Vec<String>> {
    let mut values: Vec<Option<String>> = vec![None; names.len()];
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        let Some(at) = names.iter().position(|name| name == word) else {
            return Err(fail(&format!("unknown option {word}")));
        };
        let value = words
            .next()
            .ok_or_else(|| fail(&format!("{word} needs a value")))?;
        if values[at].replace((*value).to_owned()).is_some() {
            return Err(fail(&format!("{word} given twice")));
        }
    }
    names
        .iter()
        .zip(values)
        .map(|(name, value)| value.ok_or_else(|| fail(&format!("{name} is missing"))))
        .collect()
}

fn git(root: &Path, args: &[&str]) -> Option<String> {
    out_quiet(Command::new("git").arg("-C").arg(root).args(args)).map(|s| s.trim().to_owned())
}

/// The checkout is `commit` with nothing tracked changed: what the build
/// stamp (`baylee-build`) then says of every program, and what a deploy
/// checks on the new gateway's `/info`.
pub(crate) fn checkout_is(root: &Path, commit: &str) -> Run {
    let head = git(root, &["rev-parse", "HEAD"]);
    if head.as_deref() != Some(commit) {
        return Err(fail(&format!(
            "the checkout is at {}, not {commit} (or git is missing: the programs would name no commit)",
            head.as_deref().unwrap_or("nothing git can tell")
        )));
    }
    let changed = git(root, &["status", "--porcelain", "--untracked-files=no"]);
    if changed.as_deref() != Some("") {
        return Err(fail(
            "the checkout has changed tracked files: the programs would say they are not the commit",
        ));
    }
    Ok(())
}

pub(crate) fn tool(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_owned())
}

/// The parts of a server package, each built on a machine of its own in the
/// release workflow (and one after the other by `build`): the server's
/// programs with the Tower's and Adventure's, each engine variant from its
/// own profile, and the static trees. The variants are separate cargo runs
/// in separate target directories wherever they are built
/// (`deploy/build.rs`), so building them apart changes nothing of them.
const PARTS: [&str; 5] = [
    "programs",
    "engine-standard",
    "engine-standard-loops",
    "engine-tower",
    "trees",
];

/// The build in the working directory, which must be `commit`, clean.
fn builder_here(commit: &str) -> Run<(PathBuf, [String; 3])> {
    let root = std::env::current_dir().map_err(|_| fail("no working directory"))?;
    checkout_is(&root, commit)?;
    Ok((
        root,
        [
            tool("CARGO", "cargo"),
            tool("RUSTC", "rustc"),
            tool("RUSTUP", "rustup"),
        ],
    ))
}

pub(crate) fn copy_into(from: &Path, dir: &Path, name: &str) -> Run {
    fs::create_dir_all(dir).map_err(|e| fail(&format!("{}: {e}", dir.display())))?;
    fs::copy(from, dir.join(name)).map_err(|e| fail(&format!("{name}: {e}")))?;
    Ok(())
}

/// `part <part> <out>`: builds one part into a new `out`: `programs/`,
/// `profiles/<variant>.profdata`, `trees/<tree>/`, and the compiler
/// (`rustc`) and commit (`commit`) it was built with.
fn part(name: &str, out: &Path, commit: &str) -> Run {
    if !PARTS.contains(&name) {
        return Err(fail(&format!(
            "{name:?} is not a part ({})",
            PARTS.join(", ")
        )));
    }
    let (root, [cargo, rustc, rustup]) = builder_here(commit)?;
    // Steps run in directories of their own (trunk in the client's): a
    // relative `out` would land beside each of them, not here.
    let out = &root.join(out);
    let build = Build {
        who: TAG,
        root: &root,
        cargo: &cargo,
        rustc: &rustc,
        rustup: &rustup,
        profile: RELEASE,
        env: &[],
        // The production server runs both; a server without them installs
        // neither (`deploy/tower.rs`, `deploy/world.rs`).
        tower: true,
    };
    fs::create_dir(out).map_err(|e| fail(&format!("{}: {e}", out.display())))?;
    let programs = out.join("programs");
    match name {
        "programs" => {
            build.servers()?;
            build.world()?;
            let release = build.release();
            let gateway = fs::read(release.join("baylee-gateway"))
                .map_err(|e| fail(&format!("the gateway: {e}")))?;
            if !gateway
                .windows(commit.len())
                .any(|w| w == commit.as_bytes())
            {
                return Err(fail("the gateway's build stamp does not name the commit"));
            }
            debug_assert!(WORLD_BINARIES.iter().all(|n| package::PROGRAMS.contains(n)));
            for program in package::PROGRAMS
                .into_iter()
                .filter(|p| !p.starts_with("baylee-engine-"))
            {
                copy_into(&release.join(program), &programs, program)?;
            }
        }
        "trees" => {
            // So a server that takes the package builds nothing: the browser
            // client (trunk, as the server built it) and the feedback
            // service's web UI (npm).
            let play = out.join("trees/play");
            if !build.play(&tool("TRUNK", "trunk"), &play) {
                return Err(fail("the browser client did not build"));
            }
            let feedback = build
                .feedback_web(&tool("NPM", "npm"))
                .ok_or_else(|| fail("the feedback web UI did not build"))?;
            copy_tree(&root.join(feedback), &out.join("trees/feedback-web"))
                .map_err(|e| fail(&format!("the feedback web UI: {e}")))?;
        }
        engine => {
            let variant = engine.strip_prefix("engine-").unwrap_or_default();
            let artifact = baylee_pgo::EngineArtifact::named(variant)
                .ok_or_else(|| fail(&format!("{variant:?} is no engine variant")))?;
            let plan = build.engine_plan(commit)?;
            let (program, profile) = build.engine(&plan, artifact)?;
            copy_into(&program, &programs, artifact.binary())?;
            copy_into(
                &profile,
                &out.join("profiles"),
                &format!("{}.profdata", artifact.name()),
            )?;
        }
    }
    checkout_is(&root, commit)?;
    let compiler = out_quiet(Command::new(&rustc).arg("-vV"))
        .ok_or_else(|| fail("rustc -vV did not answer"))?;
    fs::write(out.join("rustc"), compiler).map_err(|e| fail(&format!("rustc: {e}")))?;
    fs::write(out.join("commit"), format!("{commit}\n"))
        .map_err(|e| fail(&format!("commit: {e}")))?;
    say(&format!("built the {name} part of {commit}"));
    Ok(())
}

/// Packs the browser client where the machine that built it had no packer.
fn packed_here(play: &Path) {
    if let Ok(size) = crate::webclient::check(play) {
        let packed = crate::webclient::pack_all(&size).join(", ");
        say(&format!("browser client: {packed}"));
    }
}

/// `pack <parts> <out>`: the package from every part under `parts` (one
/// directory each, as the workflow downloads them): each program, profile
/// and tree once, all of them, every part of this commit and built by one
/// compiler.
fn pack(parts: &Path, out: &Path, version: &str, commit: &str) -> Run {
    if !package::valid_version(version) {
        return Err(fail(&format!("{version:?} is not a version")));
    }
    let read_dir = |dir: &Path| -> Run<Vec<fs::DirEntry>> {
        let mut entries: Vec<fs::DirEntry> = fs::read_dir(dir)
            .map_err(|e| fail(&format!("{}: {e}", dir.display())))?
            .filter_map(Result::ok)
            .collect();
        entries.sort_by_key(fs::DirEntry::file_name);
        Ok(entries)
    };
    let mut programs = std::collections::BTreeMap::new();
    let mut profiles = std::collections::BTreeMap::new();
    let mut trees = std::collections::BTreeMap::new();
    let mut compiler: Option<String> = None;
    for part in read_dir(parts)? {
        let dir = part.path();
        let said = |file: &str| fs::read_to_string(dir.join(file)).unwrap_or_default();
        if said("commit").trim() != commit {
            return Err(fail(&format!(
                "{} is not a part of {commit}",
                dir.display()
            )));
        }
        let rustc = said("rustc");
        if compiler.get_or_insert_with(|| rustc.clone()) != &rustc {
            return Err(fail("the parts were built by different compilers"));
        }
        let gather = |sub: &str, into: &mut std::collections::BTreeMap<String, PathBuf>| -> Run {
            if !dir.join(sub).is_dir() {
                return Ok(());
            }
            for entry in read_dir(&dir.join(sub))? {
                let name = entry.file_name().to_string_lossy().into_owned();
                if into.insert(name.clone(), entry.path()).is_some() {
                    return Err(fail(&format!("{sub}/{name} is in two parts")));
                }
            }
            Ok(())
        };
        gather("programs", &mut programs)?;
        gather("profiles", &mut profiles)?;
        gather("trees", &mut trees)?;
    }
    let names: Vec<&str> = programs.keys().map(String::as_str).collect();
    if names != {
        let mut all = package::PROGRAMS.to_vec();
        all.sort_unstable();
        all
    } {
        return Err(fail(&format!(
            "the parts hold {names:?}, not every program of a package"
        )));
    }
    // One directory of programs for the archive.
    let merged = out.with_extension("programs");
    let _ = fs::remove_dir_all(&merged);
    for (name, path) in &programs {
        copy_into(path, &merged, name)?;
    }
    let mut variants = Vec::new();
    for artifact in baylee_pgo::EngineArtifact::ALL {
        let profile = profiles
            .get(&format!("{}.profdata", artifact.name()))
            .ok_or_else(|| fail(&format!("no profile of the {} engine", artifact.name())))?;
        variants.push((artifact.name(), artifact.binary(), profile.as_path()));
    }
    let mut tree_dirs = Vec::new();
    for tree in package::TREES {
        let dir = trees
            .get(tree)
            .ok_or_else(|| fail(&format!("no {tree} tree")))?;
        if tree == "play" {
            packed_here(dir);
        }
        tree_dirs.push((tree, dir.as_path()));
    }
    let run = std::env::var("GITHUB_RUN_ID").unwrap_or_default();
    let packed = package::pack(
        &Built {
            programs: &merged,
            version,
            commit,
            glibc: package::GLIBC,
            run: &run,
            rustc: compiler.as_deref().unwrap_or_default(),
            profiles: &variants,
            trees: &tree_dirs,
        },
        out,
    );
    let _ = fs::remove_dir_all(&merged);
    packed.map_err(|e| fail(&format!("packing: {e}")))?;
    say(&format!(
        "packed {} programs and {} trees of {commit} into {}",
        programs.len(),
        tree_dirs.len(),
        out.display()
    ));
    Ok(())
}

/// `build <out>`: every part on this machine, one after the other, into
/// `<out>/parts/`, then the package into `<out>/package/`.
fn build(out: &Path, version: &str, commit: &str) -> Run {
    if !package::valid_version(version) {
        return Err(fail(&format!("{version:?} is not a version")));
    }
    let parts = out.join("parts");
    fs::create_dir_all(&parts).map_err(|e| fail(&format!("{}: {e}", parts.display())))?;
    for name in PARTS {
        part(name, &parts.join(name), commit)?;
    }
    pack(&parts, &out.join("package"), version, commit)
}

/// A package's three files in `dir`, by the tag's version.
struct Files {
    names: Names,
    manifest: Vec<u8>,
    archive: PathBuf,
    signature: Option<Vec<u8>>,
}

fn files(dir: &Path, tag: &str) -> Run<Files> {
    let version = tag
        .strip_prefix('v')
        .filter(|v| package::valid_version(v))
        .ok_or_else(|| fail(&format!("{tag:?} is not v and a version")))?;
    let names = Names::of(version);
    let manifest = fs::read(dir.join(&names.manifest))
        .map_err(|e| fail(&format!("{}: {e}", names.manifest)))?;
    let signature = fs::read(dir.join(&names.signature)).ok();
    Ok(Files {
        archive: dir.join(&names.archive),
        names,
        manifest,
        signature,
    })
}

/// A directory to unpack into, gone again once `check` has looked.
fn with_scratch<T>(check: impl FnOnce(&Path) -> T) -> Run<T> {
    let scratch = std::env::temp_dir().join(format!(
        "{TAG}-{}-{}",
        std::process::id(),
        package::new_seed_text()
            .map_err(|_| fail("no entropy"))?
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .take(12)
            .collect::<String>()
    ));
    let result = check(&scratch);
    let _ = fs::remove_dir_all(&scratch);
    Ok(result)
}

fn refused(what: &str, why: &Refused) -> Stop {
    fail(&format!("{what}: {why}"))
}

fn selftest(dir: &Path, tag: &str, commit: &str) -> Run {
    let files = files(dir, tag)?;
    let seed = package::new_seed_text().map_err(|_| fail("no entropy"))?;
    let key = package::signing_key(&seed).ok_or_else(|| fail("a fresh seed did not make a key"))?;
    let signature = package::sign(&key, &files.manifest);
    let verdict = with_scratch(|scratch| {
        package::verify(
            &Package {
                manifest: &files.manifest,
                signature: Some(signature.as_bytes()),
                archive: Some(&files.archive),
            },
            &[key.verifying_key()],
            &Expect {
                tag,
                commit,
                glibc: None,
                quick: false,
            },
            scratch,
        )
    })?;
    let manifest = verdict.map_err(|why| refused("the package fails a deploy's check", &why))?;
    say(&format!(
        "{} passes a deploy's whole check ({} programs, signed with a throwaway key)",
        files.names.manifest,
        manifest.programs.len()
    ));
    Ok(())
}

/// The seeds that sign: one for every key the repository lists, in its order.
/// Without one of them the release would never reach a gateway whose operator's
/// program knows that key alone (docs/releasing.md §"Who else takes it"). A
/// seed whose key is not listed yet signs nothing.
fn signers<'a>(
    seeds: &'a [SigningKey],
    listed: &[VerifyingKey],
) -> Result<Vec<&'a SigningKey>, String> {
    let of = |known: &VerifyingKey| seeds.iter().find(|seed| seed.verifying_key() == *known);
    listed
        .iter()
        .map(|known| {
            of(known).ok_or_else(|| {
                let has: Vec<_> = seeds
                    .iter()
                    .map(|seed| package::public_text(&seed.verifying_key()))
                    .collect();
                format!(
                    "scripts/server/server-release-keys lists {} and {SEED} has no seed for it, only for {}: gateways that know that key alone would never take this release (docs/releasing.md §\"Rotating the server key\")",
                    package::public_text(known),
                    has.join(" and ")
                )
            })
        })
        .collect()
}

fn sign(dir: &Path, tag: &str, commit: &str) -> Run {
    let mut seed = std::env::var(SEED).unwrap_or_default();
    if seed.trim().is_empty() {
        return Err(fail(&format!(
            "{SEED} is not set: the server package is not signed (the `server-release` environment's secret, docs/releasing.md §\"The server package\")"
        )));
    }
    // One a line (docs/releasing.md §"Rotating the server key").
    let seeds: Option<Vec<_>> = seed.trim().lines().map(package::signing_key).collect();
    seed.clear();
    let seeds = seeds.ok_or_else(|| fail(&format!("{SEED} is not base64 of 32 bytes")))?;
    let listed = match package::parse_keys(package::REPOSITORY_KEYS) {
        Ok(keys) => keys,
        Err(why) => {
            return Err(refused(
                "scripts/server/server-release-keys (add the key's public half before a tag)",
                &why,
            ));
        }
    };
    let keys = signers(&seeds, &listed).map_err(|why| fail(&why))?;
    for seed in seeds.iter().map(SigningKey::verifying_key) {
        if !listed.contains(&seed) {
            say(&format!(
                "public key {} is not in scripts/server/server-release-keys yet and signs nothing",
                package::public_text(&seed)
            ));
        }
    }
    let public: Vec<_> = listed.iter().map(package::public_text).collect();
    let public = public.join(" and ");
    let files = files(dir, tag)?;
    let checked = with_scratch(|scratch| {
        package::check_signed(
            &Package {
                manifest: &files.manifest,
                signature: None,
                archive: Some(&files.archive),
            },
            &Expect {
                tag,
                commit,
                glibc: None,
                quick: false,
            },
            scratch,
        )
    })?;
    checked.map_err(|why| refused("the package is not what it says", &why))?;
    let signature: String = keys
        .iter()
        .map(|key| package::sign(key, &files.manifest))
        .collect();
    // Each program has to find the one key it may know.
    for key in &listed {
        package::check_signature(&files.manifest, signature.as_bytes(), &[*key])
            .map_err(|why| refused("the new signature", &why))?;
    }
    fs::write(dir.join(&files.names.signature), &signature)
        .map_err(|e| fail(&format!("{}: {e}", files.names.signature)))?;
    say(&format!(
        "signed {} with public key {public}",
        files.names.manifest
    ));
    Ok(())
}

fn verify_by_hand(dir: &Path, tag: &str, commit: &str, keys: &Path) -> Run {
    let text = fs::read_to_string(keys).map_err(|e| fail(&format!("{}: {e}", keys.display())))?;
    let keys = package::parse_keys(&text).map_err(|why| refused("the key file", &why))?;
    let files = files(dir, tag)?;
    let verdict = with_scratch(|scratch| {
        package::verify(
            &Package {
                manifest: &files.manifest,
                signature: files.signature.as_deref(),
                archive: Some(files.archive.as_path()).filter(|p| p.is_file()),
            },
            &keys,
            &Expect {
                tag,
                commit,
                glibc: None,
                quick: false,
            },
            scratch,
        )
    })?;
    let manifest = verdict.map_err(|why| refused("refused", &why))?;
    println!(
        "{}: verified, {} programs of {} ({})",
        files.names.manifest,
        manifest.programs.len(),
        manifest.commit,
        manifest.tag
    );
    Ok(())
}

fn default_key_path() -> Run<PathBuf> {
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .ok_or_else(|| fail("HOME is not set"))?;
    Ok(PathBuf::from(home)
        .join(".config")
        .join("baylee-release")
        .join("server-signing.key"))
}

/// Makes the key at `path`, or reads the one there, and prints its public
/// half. An existing key is never overwritten.
fn key(path: &Path) -> Run {
    if path.exists() {
        let seed =
            fs::read_to_string(path).map_err(|e| fail(&format!("{}: {e}", path.display())))?;
        let key = package::signing_key(&seed)
            .ok_or_else(|| fail(&format!("{} holds no key", path.display())))?;
        println!(
            "{} already holds a key; it is left as it is.",
            path.display()
        );
        println!("public key: {}", package::public_text(&key.verifying_key()));
        return Ok(());
    }
    let dir = path
        .parent()
        .ok_or_else(|| fail(&format!("{} has no directory", path.display())))?;
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder
        .create(dir)
        .map_err(|e| fail(&format!("{}: {e}", dir.display())))?;
    let mut seed = package::new_seed_text().map_err(|_| fail("no entropy"))?;
    let key = package::signing_key(&seed).ok_or_else(|| fail("a fresh seed did not make a key"))?;
    let written = write_private(path, &format!("{seed}\n"));
    seed.clear();
    written.map_err(|e| fail(&format!("{}: {e}", path.display())))?;
    let public = package::public_text(&key.verifying_key());
    println!(
        "wrote a new server signing key to {} (mode 600)",
        path.display()
    );
    println!("public key: {public}");
    println!();
    println!("Next (docs/releasing.md §\"The server key, once\"):");
    println!("  1. back the file up offline; a lost key is replaced, never recovered");
    println!(
        "  2. gh secret set {SEED} --env server-release < {}",
        path.display()
    );
    println!(
        "     beside a key in use: both files, one seed a line (§\"Rotating the server key\")"
    );
    println!("  3. on the server: the public key in /etc/baylee/server-release-keys (root, 0644)");
    println!("  4. put it in front of scripts/server/server-release-keys and land it");
    Ok(())
}

/// `create_new` with the mode set as the file is made, so the seed is never
/// readable by anybody else for an instant.
pub(crate) fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_is_signed_with_every_listed_key_and_no_other() {
        let seeds = [1, 2, 3].map(|seed| SigningKey::from_bytes(&[seed; 32]));
        let [old, new, other] = seeds.each_ref().map(SigningKey::verifying_key);
        let signs = |seeds: &[SigningKey], listed: &[VerifyingKey]| {
            let keys = signers(seeds, listed)?;
            Ok::<_, String>(
                keys.iter()
                    .map(|key| key.verifying_key())
                    .collect::<Vec<_>>(),
            )
        };
        // The way of a new key: into the secret first, then into the list.
        assert_eq!(signs(&seeds[..1], &[old]), Ok(vec![old]));
        assert_eq!(signs(&seeds[..2], &[old]), Ok(vec![old]));
        assert_eq!(signs(&seeds[..2], &[new, old]), Ok(vec![new, old]));
        // Out of the list, it signs no more.
        assert_eq!(signs(&seeds[..2], &[new]), Ok(vec![new]));
        for (seeds, listed, missing) in [
            (&seeds[1..2], &[new, old][..], old),
            (&seeds[..1], &[other][..], other),
        ] {
            let why = signs(seeds, listed).unwrap_err();
            assert!(why.contains(&package::public_text(&missing)), "{why}");
        }
    }
}
