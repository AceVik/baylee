//! The Android test build's way to a release of its own.
//!
//! A tag ships without it: the APK is built on the owner's Mac and may come
//! hours after the desktop packages are out. It goes unsigned to the private
//! draft `client-profiles` ([`handoff::send`]); the workflow `android.yml`,
//! started at the tag, takes it from there, signs it with the Android key,
//! checks the result against the build's record and the tag's commit here
//! ([`stage`]), signs it like an archive and publishes it as
//! [`release::android_tag`]
//! (`docs/mobile/package.md` §"The Android package of a release"). A package
//! signed by the owner's hand goes the same way ([`handoff::upload`]) and is
//! not signed again. iOS has no part in it.

use super::artifacts::{checksum, digest};
use anyhow::{Context, Result, ensure};
use baylee_update::{Version, release, version};
use serde::Deserialize;
use serde_json::json;
use std::{collections::BTreeSet, fs, io::Write as _, path::Path, process::Command};
use tempfile::NamedTempFile;

mod contents;
pub(super) mod handoff;

#[cfg(test)]
mod tests;

/// The SHA-256 of the certificate every published Android package of Baylee
/// is signed with, first `0.4.4-beta.o1`. It is public, and the one place it
/// is written down: a phone replaces the installed app only by a package of
/// the same certificate, so a package of another one must not go out.
const CERTIFICATE: &str = "6d0fe9099304533ff71fc23d2e599d0e001c697b11f628c389de60c0d0dc9f8b";

/// The certificate a package has to have: the pinned one. Whoever starts the
/// workflow may name it too, and naming another stops the run.
pub(super) fn certificate(named: &str) -> Result<&'static str> {
    ensure!(
        named.is_empty() || named == CERTIFICATE,
        "that is not the certificate of Baylee's Android packages, which is {CERTIFICATE}"
    );
    Ok(CERTIFICATE)
}

/// The manifest of the package, named as the signer looks for it: for what
/// stands behind the version in the package's own name.
const MANIFEST: &str = "android-arm64-test.manifest.json";

/// What the building machine says about a package (`baylee-dev`'s
/// `mobile_release::output::record`): about the unsigned one, or, with the
/// certificate, about the one the owner signed there.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u32,
    commit: String,
    platform: String,
    version: String,
    build: u32,
    sha256: String,
    certificate_sha256: Option<String>,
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

fn record(path: &Path, commit: &str, version: &Version) -> Result<Record> {
    ensure!(
        fs::metadata(path)?.len() <= 16_384,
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
            && record
                .certificate_sha256
                .as_ref()
                .is_none_or(|certificate| lower_hex(certificate, 64))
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

/// The draft's two files for `commit`, signed by the owner's hand.
fn files(commit: &str) -> [String; 2] {
    ["apk", "json"].map(|ext| format!("mobile-android-{commit}.{ext}"))
}

/// The draft's two files for `commit` that `android.yml` has yet to sign.
fn unsigned_files(commit: &str) -> [String; 2] {
    ["apk", "json"].map(|ext| format!("mobile-android-{commit}-unsigned.{ext}"))
}

/// Whether `apk` is the file its record describes.
fn recorded(apk: &Path, record: &Record) -> Result<()> {
    ensure!(
        apk.metadata()?.len() == record.bytes && digest(apk)? == record.sha256,
        "the APK differs from its build record"
    );
    Ok(())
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
/// the APK under its public name with its checksum and its manifest, which
/// the updates' signer holds it to, into `out`, and answers the paragraph
/// the release's notes gain. `certificate` is the SHA-256 the
/// APK has to be signed with; `signer` reads the APK's own.
///
/// The handoff is the APK the owner signed with its record, or the unsigned
/// one with its record and beside them the APK the workflow made of it. The
/// record then describes the unsigned file, so the signed one has to hold
/// the same files and nothing else but its signature.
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
    let [unsigned, unsigned_json] = unsigned_files(commit);
    let by_workflow = input.join(&unsigned_json).try_exists()?;
    let (built, json) = if by_workflow {
        (unsigned, unsigned_json)
    } else {
        (apk.clone(), json)
    };
    let mut expected = BTreeSet::from([apk.clone(), built.clone(), json.clone()]);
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
    let record = record(&input.join(json), commit, &version)?;
    ensure!(
        record.certificate_sha256.as_deref() == (!by_workflow).then_some(certificate),
        "the build record names another signing certificate"
    );

    fs::create_dir_all(out)?;
    let name = release::apk_name(&version.to_string());
    let sum = format!("{name}.sha256");
    let manifest = MANIFEST.to_owned();
    for file in [&name, &sum, &manifest] {
        ensure!(
            !out.join(file).try_exists()?,
            "Android output already exists: {file}"
        );
    }
    let mut app = NamedTempFile::new_in(out)?;
    std::io::copy(&mut fs::File::open(input.join(apk))?, &mut app)?;
    if by_workflow {
        let built = input.join(built);
        recorded(&built, &record)?;
        contents::only_signed(&built, app.path())?;
    } else {
        recorded(app.path(), &record)?;
    }
    ensure!(
        signer(app.path())? == certificate,
        "the APK is signed with another certificate"
    );
    let sha = digest(app.path())?;
    let mut receipt = NamedTempFile::new_in(out)?;
    receipt.write_all(checksum(&sha, &name).as_bytes())?;
    let mut says = NamedTempFile::new_in(out)?;
    let data = json!({"repository": "AceVik/baylee", "commit": commit,
        "version": version.to_string(), "archive": name, "sha256": sha});
    writeln!(says, "{data}")?;
    app.persist_noclobber(out.join(&name))?;
    receipt.persist_noclobber(out.join(&sum))?;
    says.persist_noclobber(out.join(&manifest))?;

    let releases = "https://github.com/AceVik/baylee/releases";
    let tag = release::android_tag(&version);
    Ok(format!(
        "{NOTICE}\n\n\
         [{name}]({releases}/download/{tag}/{name}) for phones and tablets with 64-bit ARM and \
         Android 8 or later. Allow your browser to install apps when Android asks. A newer \
         version installs over this one.\n\n\
         [Baylee {version}]({releases}/tag/v{version}) says what is new and has the packages for \
         Windows, macOS and Linux.\n\n\
         SHA-256 `{sha}`\\\n\
         Signing certificate, SHA-256 `{certificate}`\n"
    ))
}

/// What the client's badge and first start say (`TestNotice*` in
/// `interface/shell-session.ftl`); a test holds the two together.
pub(super) const NOTICE: &str = "This is a test version for Android. It isn't as far along as the \
     desktop version, touch controls above all. Some things that work on the desktop may not work \
     properly here yet. For the full experience, use Baylee on Windows, Linux or Mac.";
