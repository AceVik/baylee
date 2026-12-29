//! Signs release archives, and checks that the client would accept them.
//!
//!     baylee-update-sign sign <archive>...
//!     baylee-update-sign verify [--key <base64>]... <archive>...
//!     baylee-update-sign release <dir> --version <version> --commit <sha>
//!
//! `sign` reads the seed from `BAYLEE_UPDATE_SIGNING_KEY` (base64 of 32
//! bytes, the Actions secret) and writes `<archive>.sig` beside each
//! archive. `verify` checks every `<archive>.sig` against the keys the
//! client is compiled with (`baylee_update::sign::TRUSTED_KEYS`), or against
//! the `--key`s given instead; the release workflow runs it after signing,
//! so a secret that does not match the client's keys fails the release
//! rather than every player's update. The seed is never printed.
//!
//! `release` is the release workflow's step (#326, `docs/releasing.md`
//! §"Signing"). It first holds every `.zip`, `.tar.gz` and `.apk` in `<dir>`
//! to the release it is signed for: the package's manifest beside it
//! ([`Manifest`]) must name this repository, version and commit and the
//! archive's own SHA-256. On a tag (`GITHUB_REF_TYPE`, `GITHUB_REF_NAME`)
//! the version must be the tag's, and a desktop package one built in `dist`.
//! Then it signs them all, verifies each signature as `verify` does and
//! checks that none is missing. Without the secret, a tag fails, because a
//! release is never published unsigned again, and a dry run says so and
//! signs nothing, its packages checked all the same.
//! `BAYLEE_UPDATE_VERIFY_KEY` replaces the compiled keys for that check; only
//! this binary's tests set it, the release workflow never does.

use baylee_update::sign;
use sha2::{Digest as _, Sha256};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

/// The repository a package must say it was built in.
const REPOSITORY: &str = "AceVik/baylee";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.split_first() {
        Some((command, rest)) if command == "sign" => sign_all(rest),
        Some((command, rest)) if command == "verify" => verify_all(rest),
        Some((command, [dir, version_flag, version, commit_flag, commit]))
            if command == "release" && version_flag == "--version" && commit_flag == "--commit" =>
        {
            release(Path::new(dir), version, commit)
        }
        _ => Err("usage: baylee-update-sign sign|verify [--key <base64>]... <archive>... | release <dir> --version <version> --commit <sha>".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("baylee-update-sign: {err}");
            ExitCode::FAILURE
        }
    }
}

fn sign_all(files: &[String]) -> Result<(), String> {
    if files.is_empty() {
        return Err("no archive to sign".into());
    }
    let seed = std::env::var("BAYLEE_UPDATE_SIGNING_KEY").unwrap_or_default();
    if seed.trim().is_empty() {
        return Err("BAYLEE_UPDATE_SIGNING_KEY is not set".into());
    }
    let key =
        sign::signing_key(&seed).map_err(|err| format!("BAYLEE_UPDATE_SIGNING_KEY: {err}"))?;
    println!(
        "signing with public key {}",
        sign::public_text(&key.verifying_key())
    );
    for file in files {
        let bytes = std::fs::read(file).map_err(|err| format!("{file}: {err}"))?;
        std::fs::write(format!("{file}.sig"), sign::sign(&key, &bytes))
            .map_err(|err| format!("{file}.sig: {err}"))?;
        println!("signed {file}");
    }
    Ok(())
}

fn verify_all(args: &[String]) -> Result<(), String> {
    let mut keys = Vec::new();
    let mut files = Vec::new();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--key" {
            let text = rest.next().ok_or("--key needs a value")?;
            keys.push(sign::public_key(text).map_err(|err| format!("--key: {err}"))?);
        } else {
            files.push(arg);
        }
    }
    if keys.is_empty() {
        keys = sign::trusted_keys();
    }
    if files.is_empty() {
        return Err("no archive to verify".into());
    }
    for file in files {
        let bytes = std::fs::read(file).map_err(|err| format!("{file}: {err}"))?;
        let sig =
            std::fs::read(format!("{file}.sig")).map_err(|err| format!("{file}.sig: {err}"))?;
        let which = sign::verify(&bytes, &sig, &keys).map_err(|err| format!("{file}: {err}"))?;
        println!("verified {file} (key {which})");
    }
    Ok(())
}

/// What a package says of itself: `<label>.manifest.json`, `<label>` being
/// what its archive's name holds behind the version. `cargo tools release`
/// writes it (`write`, `legacy-archives`, `android-assets`); fields only
/// others read are left out here.
#[derive(serde::Deserialize)]
struct Manifest {
    repository: String,
    commit: String,
    version: String,
    archive: String,
    sha256: String,
    /// The installers published beside the archive, with their SHA-256.
    #[serde(default)]
    installers: BTreeMap<String, String>,
    /// The cargo profile of a desktop package's programs.
    profile: Option<String>,
}

/// What stands behind the version in a package's name, and whether it is a
/// desktop package; nothing for a name no package of this version has.
fn label<'a>(name: &'a str, version: &str) -> Option<(&'a str, bool)> {
    if let Some(rest) = name.strip_prefix(&format!("baylee-client-{version}-")) {
        return rest
            .strip_suffix(".zip")
            .or_else(|| rest.strip_suffix(".tar.gz"))
            .map(|label| (label, true));
    }
    name.strip_prefix(&format!("Baylee-{version}-"))?
        .strip_suffix(".apk")
        .map(|label| (label, false))
}

/// Holds one archive to its manifest, and that to the version and commit
/// being released; `tag`: only a `dist` build is a desktop package.
fn belongs(archive: &Path, version: &str, commit: &str, tag: bool) -> Result<(), String> {
    let name = archive
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("a file name that is no text")?;
    let (label, desktop) =
        label(name, version).ok_or_else(|| format!("{name} is no package of version {version}"))?;
    let path = archive.with_file_name(format!("{label}.manifest.json"));
    let bytes = std::fs::read(&path).map_err(|err| format!("{}: {err}", path.display()))?;
    let manifest: Manifest =
        serde_json::from_slice(&bytes).map_err(|err| format!("{}: {err}", path.display()))?;
    for (field, says, wanted) in [
        ("repository", manifest.repository.as_str(), REPOSITORY),
        ("version", &manifest.version, version),
        ("commit", &manifest.commit, commit),
        ("archive", &manifest.archive, name),
    ] {
        if says != wanted {
            return Err(format!(
                "{label}.manifest.json names the {field} {says:?}, not {wanted:?}"
            ));
        }
    }
    if tag && desktop && manifest.profile.as_deref() != Some("dist") {
        return Err(format!(
            "{name} is not built in dist, which is all a tag ships"
        ));
    }
    let files = std::iter::once((name, &manifest.sha256)).chain(
        manifest
            .installers
            .iter()
            .map(|(name, sha)| (name.as_str(), sha)),
    );
    for (file, sha256) in files {
        if file.contains(['/', '\\']) {
            return Err(format!("{label}.manifest.json names the path {file:?}"));
        }
        let path = archive.with_file_name(file);
        let bytes = std::fs::read(&path).map_err(|err| format!("{}: {err}", path.display()))?;
        if sign::hex_of(&Sha256::digest(&bytes)) != *sha256 {
            return Err(format!(
                "{file} is not the file {label}.manifest.json names"
            ));
        }
    }
    println!("{name} is version {version} built from {commit}");
    Ok(())
}

/// Signs and verifies a release directory's archives (see the module doc).
fn release(dir: &Path, version: &str, commit: &str) -> Result<(), String> {
    let tag = std::env::var("GITHUB_REF_TYPE").as_deref() == Ok("tag");
    if commit.len() != 40
        || !commit
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(format!("{commit:?} is no full commit"));
    }
    if tag {
        let name = std::env::var("GITHUB_REF_NAME").unwrap_or_default();
        if name.strip_prefix('v') != Some(version) {
            return Err(format!("the tag {name:?} is not version {version}'s"));
        }
    }
    let mut archives: Vec<String> = std::fs::read_dir(dir)
        .map_err(|err| format!("{}: {err}", dir.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| {
            let name = path.to_string_lossy();
            [".zip", ".tar.gz", ".apk"]
                .iter()
                .any(|ext| name.ends_with(ext))
        })
        .map(|path| path.display().to_string())
        .collect();
    archives.sort();
    if archives.is_empty() {
        println!("::error::no release archive in {}", dir.display());
        return Err("no release archive".into());
    }
    for archive in &archives {
        belongs(Path::new(archive), version, commit, tag).map_err(|err| {
            println!("::error::{err}");
            err
        })?;
    }
    if std::env::var("BAYLEE_UPDATE_SIGNING_KEY")
        .unwrap_or_default()
        .trim()
        .is_empty()
    {
        if tag {
            println!(
                "::error::BAYLEE_UPDATE_SIGNING_KEY is not set; a tag never publishes unsigned archives"
            );
            return Err("BAYLEE_UPDATE_SIGNING_KEY is not set".into());
        }
        println!("::warning::BAYLEE_UPDATE_SIGNING_KEY is not set; this dry run signs nothing");
        return Ok(());
    }
    sign_all(&archives)?;
    let mut verify = Vec::new();
    if let Ok(key) = std::env::var("BAYLEE_UPDATE_VERIFY_KEY")
        && !key.is_empty()
    {
        verify.extend(["--key".to_owned(), key]);
    }
    verify.extend(archives.iter().cloned());
    verify_all(&verify)?;
    for archive in &archives {
        let signed = std::fs::metadata(format!("{archive}.sig")).is_ok_and(|m| m.len() > 0);
        if !signed {
            println!("::error::{archive} has no signature");
            return Err(format!("{archive} has no signature"));
        }
    }
    println!("signed and verified {} archives", archives.len());
    Ok(())
}
