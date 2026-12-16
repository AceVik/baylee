//! `baylee-server-package`: the release pipeline's half of the server
//! package ([`crate::package`], `docs/releasing.md` §"The server package").
//!
//! ```text
//! baylee-server-package build <out> --version <v> --commit <c>
//! baylee-server-package selftest <dir> --tag <t> --commit <c>
//! baylee-server-package sign <dir> --tag <t> --commit <c>
//! baylee-server-package verify <dir> --tag <t> --commit <c> --keys <file>
//! baylee-server-package key [--out <file>]
//! ```
//!
//! - `build`, in a checkout of `<c>`, clean: builds what `baylee-deploy stage`
//!   builds on the server, in the same steps (`deploy/build.rs`), with the
//!   Tower's and Adventure's programs; checks that the checkout stayed `<c>`
//!   and clean, so every program's stamp names it, built clean; copies the
//!   programs to `<out>/programs/` and packs them into `<out>/package/`
//!   with the unsigned manifest. No secret is near it.
//! - `selftest`: signs `<dir>`'s manifest with a key made for the moment and
//!   runs a deploy's whole check on the package, so a dry run tests the
//!   format end to end without the real key.
//! - `sign`: the same check without a signature (the commit, the tag, the
//!   archive, every program), then the signature with the seed in
//!   `BAYLEE_SERVER_SIGNING_KEY`, held to the repository's key list
//!   (`scripts/server/server-release-keys`), so a secret that is not the
//!   listed key fails the release rather than every deploy. The seed is
//!   never printed.
//! - `verify`: a deploy's whole check by hand, against a key file.
//! - `key`: makes the server release key, the seed only into `<file>`
//!   (default `~/.config/baylee-release/server-signing.key`, 0600, never
//!   overwritten), and prints the public half.
//!
//! The program is also cargo's rustc wrapper during the profile-guided
//! build (its `main` calls `baylee_pgo::wrap_rustc` first).
use crate::deploy::build::{Build, WORLD_BINARIES};
use crate::package::{self, Built, Expect, Names, Package, Refused};
use crate::sh::{Run, Stop, log, out_quiet};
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

fn fail(msg: &str) -> Stop {
    eprintln!("{TAG}: {msg}");
    Stop(1)
}

/// `baylee-server-package <command>`; the exit status.
pub fn main(args: &[String]) -> i32 {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match words.as_slice() {
        ["build", out, rest @ ..] => options(rest, &["--version", "--commit"])
            .and_then(|o| build(Path::new(out), &o[0], &o[1])),
        ["selftest", dir, rest @ ..] => options(rest, &["--tag", "--commit"])
            .and_then(|o| selftest(Path::new(dir), &o[0], &o[1])),
        ["sign", dir, rest @ ..] => {
            options(rest, &["--tag", "--commit"]).and_then(|o| sign(Path::new(dir), &o[0], &o[1]))
        }
        ["verify", dir, rest @ ..] => options(rest, &["--tag", "--commit", "--keys"])
            .and_then(|o| verify_by_hand(Path::new(dir), &o[0], &o[1], Path::new(&o[2]))),
        ["key"] => default_key_path().and_then(|path| key(&path)),
        ["key", "--out", path] => key(Path::new(path)),
        _ => Err(fail(
            "usage: baylee-server-package build <out> --version <v> --commit <c> | selftest|sign <dir> --tag <t> --commit <c> | verify <dir> --tag <t> --commit <c> --keys <file> | key [--out <file>]",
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
fn checkout_is(root: &Path, commit: &str) -> Run {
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

fn tool(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_owned())
}

fn build(out: &Path, version: &str, commit: &str) -> Run {
    if !package::valid_version(version) {
        return Err(fail(&format!("{version:?} is not a version")));
    }
    let root = std::env::current_dir().map_err(|_| fail("no working directory"))?;
    checkout_is(&root, commit)?;
    let (cargo, rustc, rustup) = (
        tool("CARGO", "cargo"),
        tool("RUSTC", "rustc"),
        tool("RUSTUP", "rustup"),
    );
    let build = Build {
        who: TAG,
        root: &root,
        cargo: &cargo,
        rustc: &rustc,
        rustup: &rustup,
        env: &[],
        // The production server runs both; a server without them installs
        // neither (`deploy/tower.rs`, `deploy/world.rs`).
        tower: true,
    };
    build.servers()?;
    let profiles = build.engines(commit)?;
    build.world()?;
    checkout_is(&root, commit)?;
    let release = build.release();
    let gateway =
        fs::read(release.join("baylee-gateway")).map_err(|e| fail(&format!("the gateway: {e}")))?;
    if !gateway
        .windows(commit.len())
        .any(|w| w == commit.as_bytes())
    {
        return Err(fail("the gateway's build stamp does not name the commit"));
    }
    let compiler = out_quiet(Command::new(&rustc).arg("-vV"))
        .ok_or_else(|| fail("rustc -vV did not answer"))?;

    let programs = out.join("programs");
    fs::create_dir_all(&programs).map_err(|e| fail(&format!("{}: {e}", programs.display())))?;
    for name in package::PROGRAMS {
        fs::copy(release.join(name), programs.join(name))
            .map_err(|e| fail(&format!("{name}: {e}")))?;
    }
    debug_assert!(WORLD_BINARIES.iter().all(|n| package::PROGRAMS.contains(n)));
    let profiles: Vec<(&str, &str, &Path)> = profiles
        .iter()
        .map(|(artifact, path)| (artifact.name(), artifact.binary(), path.as_path()))
        .collect();
    let run = std::env::var("GITHUB_RUN_ID").unwrap_or_default();
    package::pack(
        &Built {
            programs: &programs,
            version,
            commit,
            run: &run,
            rustc: &compiler,
            profiles: &profiles,
        },
        &out.join("package"),
    )
    .map_err(|e| fail(&format!("packing: {e}")))?;
    say(&format!(
        "packed {} programs of {commit} into {}",
        package::PROGRAMS.len(),
        out.join("package").display()
    ));
    Ok(())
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

fn sign(dir: &Path, tag: &str, commit: &str) -> Run {
    let mut seed = std::env::var(SEED).unwrap_or_default();
    if seed.trim().is_empty() {
        return Err(fail(&format!(
            "{SEED} is not set: the server package is not signed (the `server-release` environment's secret, docs/releasing.md §\"The server package\")"
        )));
    }
    let key = package::signing_key(&seed);
    seed.clear();
    let key = key.ok_or_else(|| fail(&format!("{SEED} is not base64 of 32 bytes")))?;
    let listed = match package::parse_keys(package::REPOSITORY_KEYS) {
        Ok(keys) => keys,
        Err(why) => {
            return Err(refused(
                "scripts/server/server-release-keys (add the key's public half before a tag)",
                &why,
            ));
        }
    };
    let public = package::public_text(&key.verifying_key());
    if !listed.contains(&key.verifying_key()) {
        return Err(fail(&format!(
            "{SEED}'s public key {public} is not in scripts/server/server-release-keys; no server would take what it signs"
        )));
    }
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
            },
            scratch,
        )
    })?;
    checked.map_err(|why| refused("the package is not what it says", &why))?;
    let signature = package::sign(&key, &files.manifest);
    package::check_signature(&files.manifest, signature.as_bytes(), &listed)
        .map_err(|why| refused("the new signature", &why))?;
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
    println!("Next (docs/releasing.md §\"The server package\"):");
    println!("  1. put the public key in front of scripts/server/server-release-keys and land it");
    println!(
        "  2. gh secret set {SEED} --env server-release < {}",
        path.display()
    );
    println!("  3. on the server: the same line in /etc/baylee/server-release-keys (root, 0644)");
    println!("  4. back the file up offline; a lost key is replaced, never recovered");
    Ok(())
}

/// `create_new` with the mode set as the file is made, so the seed is never
/// readable by anybody else for an instant.
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}
