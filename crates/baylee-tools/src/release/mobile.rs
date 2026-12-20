//! The Android test build's way into a published release.
//!
//! A tag ships without it: the APK is signed by the owner's hand, hours after
//! the desktop packages may be out. The operator's signed build goes to the
//! private draft `client-profiles` ([`handoff::upload`]); the workflow
//! `android.yml`, started at the tag, takes it from there, checks it against
//! its build record and the tag's commit here ([`stage`]), signs it like an
//! archive and adds it to that release (`docs/mobile.md` §"The Android
//! package of a release"). iOS has no part in it.

use super::artifacts::{checksum, digest};
use anyhow::{Context, Result, ensure};
use baylee_update::{Version, release, version};
use serde::Deserialize;
use std::{collections::BTreeSet, fs, io::Write as _, path::Path, process::Command};
use tempfile::NamedTempFile;

pub(super) mod handoff;

#[cfg(test)]
mod tests;

/// What the operator's machine says about the package it signed
/// (`baylee-dev`'s `mobile_release::output::record`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u32,
    commit: String,
    platform: String,
    version: String,
    build: u32,
    sha256: String,
    certificate_sha256: String,
    profile_sha256: String,
    functions: usize,
    unmatched: usize,
    bytes: u64,
}

fn lower_hex(value: &str, len: usize) -> bool {
    value.len() == len
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn record(input: &Path, commit: &str, version: &Version) -> Result<Record> {
    let path = input.join(format!("mobile-android-{commit}.json"));
    ensure!(
        fs::metadata(&path)?.len() <= 16_384,
        "oversized Android build record"
    );
    // Keep untrusted fields out of CI logs, including serde's unknown-field errors.
    let record: Record = serde_json::from_slice(&fs::read(path)?)
        .map_err(|_| anyhow::anyhow!("invalid Android build record"))?;
    ensure!(
        record.schema == 2
            && record.platform == "android"
            && record.commit == commit
            && record.version == version.to_string(),
        "the Android build record does not identify this release"
    );
    ensure!(
        Some(record.build) == version::build_number(version),
        "the Android versionCode is not this version's"
    );
    ensure!(
        record.bytes > 0
            && lower_hex(&record.sha256, 64)
            && lower_hex(&record.certificate_sha256, 64)
            && lower_hex(&record.profile_sha256, 64),
        "invalid Android build size or SHA-256"
    );
    // Multiplication would overflow for untrusted counts near usize::MAX.
    ensure!(
        record.functions >= 50_000 && record.unmatched <= record.functions / 20,
        "the Android build needs a profile of at least 50000 functions and at most 5% unmatched"
    );
    Ok(record)
}

/// The draft's two files for `commit`.
fn files(commit: &str) -> [String; 2] {
    ["apk", "json"].map(|ext| format!("mobile-android-{commit}.{ext}"))
}

/// The SHA-256 of the one certificate that signed `apk`, as the Android
/// SDK's own verifier reads it. The tools are `ANDROID_HOME`'s.
pub(super) fn signer(apk: &Path) -> Result<String> {
    let sdk = std::env::var_os("ANDROID_HOME").context("ANDROID_HOME names no Android SDK")?;
    let tools = Path::new(&sdk).join("build-tools");
    let mut found: Vec<_> = fs::read_dir(&tools)
        .with_context(|| format!("no Android build tools in {}", tools.display()))?
        .filter_map(|entry| Some(entry.ok()?.path().join("apksigner")))
        .filter(|path| path.is_file())
        .collect();
    found.sort();
    let apksigner = found.pop().context("no apksigner in the Android SDK")?;
    let result = Command::new(apksigner)
        .args(["verify", "--print-certs"])
        .arg(apk)
        .output()
        .context("running apksigner")?;
    ensure!(
        result.status.success(),
        "apksigner does not verify the APK: {}",
        String::from_utf8_lossy(&result.stderr).trim()
    );
    certificate_of(&String::from_utf8_lossy(&result.stdout))
}

/// The one certificate digest of an apksigner report: a package signed by
/// more than one key is nobody's.
fn certificate_of(report: &str) -> Result<String> {
    let digests: BTreeSet<&str> = report
        .lines()
        .filter_map(|line| line.split_once("certificate SHA-256 digest: "))
        .map(|(_, digest)| digest.trim())
        .collect();
    let mut digests = digests.into_iter();
    match (digests.next(), digests.next()) {
        (Some(digest), None) if lower_hex(digest, 64) => Ok(digest.to_owned()),
        _ => anyhow::bail!("expected exactly one signing certificate"),
    }
}

/// Checks an isolated handoff for exactly one commit and one signer, writes
/// the APK under its public name with its checksum into `out`, and answers
/// the paragraph the release's notes gain. `certificate` is the SHA-256 the
/// owner's signing step printed; `signer` reads the APK's own.
pub(super) fn stage(
    input: &Path,
    out: &Path,
    commit: &str,
    version: &str,
    certificate: &str,
    signer: &dyn Fn(&Path) -> Result<String>,
) -> Result<String> {
    ensure!(
        lower_hex(commit, 40),
        "expected a full lowercase release commit"
    );
    let version = Version::parse(version).context("invalid release version")?;
    let [apk, json] = files(commit);
    let mut expected = BTreeSet::from([apk.clone(), json]);
    for entry in fs::read_dir(input)? {
        let entry = entry?;
        ensure!(
            entry.file_type()?.is_file()
                && entry
                    .file_name()
                    .to_str()
                    .is_some_and(|name| expected.remove(name)),
            "unexpected file in the Android handoff"
        );
    }
    ensure!(expected.is_empty(), "incomplete Android handoff");
    let record = record(input, commit, &version)?;
    ensure!(
        record.certificate_sha256 == certificate,
        "the build record names another signing certificate"
    );

    fs::create_dir_all(out)?;
    let name = release::apk_name(&version.to_string());
    let sum = format!("{name}.sha256");
    for file in [&name, &sum] {
        ensure!(
            !out.join(file).try_exists()?,
            "Android output already exists: {file}"
        );
    }
    let mut app = NamedTempFile::new_in(out)?;
    let bytes = std::io::copy(&mut fs::File::open(input.join(apk))?, &mut app)?;
    ensure!(
        bytes == record.bytes && digest(app.path())? == record.sha256,
        "the APK differs from its build record"
    );
    ensure!(
        signer(app.path())? == certificate,
        "the APK is signed with another certificate"
    );
    let mut receipt = NamedTempFile::new_in(out)?;
    receipt.write_all(checksum(&record.sha256, &name).as_bytes())?;
    app.persist_noclobber(out.join(&name))?;
    receipt.persist_noclobber(out.join(&sum))?;

    let url = format!("https://github.com/AceVik/baylee/releases/download/v{version}");
    Ok(format!(
        "## Android test version\n\n\
         {NOTICE}\n\n\
         [{name}]({url}/{name}) for phones and tablets with 64-bit ARM and Android 8 or \
         later. Allow your browser to install apps when Android asks. A newer version \
         installs over this one.\n\n\
         SHA-256 `{}`\\\n\
         Signing certificate, SHA-256 `{}`\n",
        record.sha256, record.certificate_sha256
    ))
}

/// What the client's badge and first start say (`TestNotice*` in
/// `interface/shell-session.ftl`); a test holds the two together.
pub(super) const NOTICE: &str = "This is a test version for Android. It isn't as far along as the \
     desktop version, touch controls above all. Some things that work on the desktop may not work \
     properly here yet. For the full experience, use Baylee on Windows, Linux or Mac.";
