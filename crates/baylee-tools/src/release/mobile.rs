//! Join the mobile builds to one release. Only the APK crosses the handoff.
//! The ad hoc IPA embeds registered device identifiers, so its digest comes
//! from the operator's build record and only its checksum file is public.

use super::artifacts::{checksum, digest};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{collections::BTreeSet, fs, io::Write as _, path::Path};
use tempfile::NamedTempFile;

pub(super) mod handoff;

#[cfg(test)]
mod tests;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u32,
    commit: String,
    platform: String,
    version: String,
    build: u32,
    sha256: String,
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

fn record(input: &Path, platform: &str, commit: &str, version: &str) -> Result<Record> {
    let path = input.join(format!("mobile-{platform}-{commit}.json"));
    ensure!(
        fs::metadata(&path)?.len() <= 16_384,
        "oversized {platform} build record"
    );
    // Keep untrusted fields out of CI logs, including serde's unknown-field errors.
    let record: Record = serde_json::from_slice(&fs::read(path)?)
        .map_err(|_| anyhow::anyhow!("invalid {platform} build record"))?;
    ensure!(
        record.schema == 1
            && record.platform == platform
            && record.commit == commit
            && record.version == version
            && record.build > 0,
        "{platform} build record does not identify this release"
    );
    ensure!(
        record.bytes > 0 && lower_hex(&record.sha256, 64) && lower_hex(&record.profile_sha256, 64),
        "invalid {platform} build size or SHA-256"
    );
    // Multiplication would overflow for untrusted counts near usize::MAX.
    ensure!(
        record.functions >= 50_000 && record.unmatched <= record.functions / 20,
        "{platform} PGO requires at least 50000 functions and at most 5% unmatched"
    );
    Ok(record)
}

struct Names {
    apk: String,
    ipa: String,
}

impl Names {
    fn new(version: &str) -> Result<Self> {
        ensure!(
            regex::Regex::new(
                r"\A[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*)?\z"
            )?
            .is_match(version),
            "invalid mobile release version"
        );
        Ok(Self {
            apk: format!("Baylee-{version}-arm64.apk"),
            ipa: format!("Baylee-{version}-arm64.ipa"),
        })
    }

    fn public(&self) -> [String; 3] {
        [
            self.apk.clone(),
            format!("{}.sha256", self.apk),
            format!("{}.sha256", self.ipa),
        ]
    }
}

/// Verify an isolated handoff for exactly one commit before publishing any file.
pub(super) fn stage(input: &Path, out: &Path, commit: &str, version: &str) -> Result<String> {
    ensure!(
        lower_hex(commit, 40),
        "expected a full lowercase release commit"
    );
    let names = Names::new(version)?;
    let apk = format!("mobile-android-{commit}.apk");
    let mut expected = BTreeSet::from([
        apk.clone(),
        format!("mobile-android-{commit}.json"),
        format!("mobile-ios-{commit}.json"),
    ]);
    for entry in fs::read_dir(input)? {
        let entry = entry?;
        ensure!(
            entry.file_type()?.is_file()
                && entry
                    .file_name()
                    .to_str()
                    .is_some_and(|name| expected.remove(name)),
            "unexpected file in the mobile handoff"
        );
    }
    ensure!(expected.is_empty(), "incomplete mobile handoff");
    let android = record(input, "android", commit, version)?;
    let ios = record(input, "ios", commit, version)?;
    ensure!(android.build == ios.build, "mobile build numbers differ");

    fs::create_dir_all(out)?;
    let files = names.public();
    for file in &files {
        ensure!(
            !out.join(file).try_exists()?,
            "mobile output already exists: {file}"
        );
    }
    let mut app = NamedTempFile::new_in(out)?;
    let bytes = std::io::copy(&mut fs::File::open(input.join(apk))?, &mut app)?;
    ensure!(
        bytes == android.bytes && digest(app.path())? == android.sha256,
        "Android APK differs from the build record"
    );
    let mut android_sum = NamedTempFile::new_in(out)?;
    let mut ios_sum = NamedTempFile::new_in(out)?;
    android_sum.write_all(checksum(&android.sha256, &names.apk).as_bytes())?;
    ios_sum.write_all(checksum(&ios.sha256, &names.ipa).as_bytes())?;
    for (file, name) in [app, android_sum, ios_sum].into_iter().zip(&files) {
        file.persist_noclobber(out.join(name))?;
    }

    let url = format!("https://github.com/AceVik/baylee/releases/download/v{version}");
    let [apk, apk_sum, ipa_sum] = files;
    Ok(format!(
        "## Mobile (ARM64, build {})\n\n\
         - Download [{apk}]({url}/{apk}) for Android. [SHA-256]({url}/{apk_sum}) `{}`\n\
         - The project owner provides the iOS ad hoc build to registered testers only. \
         [SHA-256]({url}/{ipa_sum}) `{}`\n",
        android.build, android.sha256, ios.sha256
    ))
}

/// Reserve only the three mobile names. Arbitrary APKs and IPAs, including
/// private handoff files and their sidecars, must never reach the upload list.
pub(super) fn candidate(name: &str) -> bool {
    name.starts_with("Baylee-")
        && ["-arm64.apk", "-arm64.apk.sha256", "-arm64.ipa.sha256"]
            .iter()
            .any(|suffix| name.ends_with(suffix))
}

/// Dry runs need no mobile input. A partial set or mixed versions cannot ship.
pub(super) fn verify_assets(out: &Path, files: &BTreeSet<String>) -> Result<()> {
    if files.is_empty() {
        return Ok(());
    }
    let version = files
        .iter()
        .find_map(|file| file.strip_prefix("Baylee-")?.strip_suffix("-arm64.apk"))
        .context("missing mobile APK")?;
    let names = Names::new(version)?;
    let [apk, apk_sum, ipa_sum] = names.public();
    ensure!(
        files.len() == 3 && files.contains(&apk_sum) && files.contains(&ipa_sum),
        "expected the APK and both checksums for one mobile release"
    );
    let app = out.join(&apk);
    // Both sidecars have the same fixed-width digest, separator, name and LF.
    for sidecar in [&apk_sum, &ipa_sum] {
        ensure!(
            fs::metadata(out.join(sidecar))?.len() == (64 + 2 + apk.len() + 1) as u64,
            "unexpected mobile checksum size"
        );
    }
    ensure!(
        fs::metadata(&app)?.len() > 0
            && fs::read_to_string(out.join(apk_sum))? == checksum(&digest(&app)?, &apk),
        "invalid Android APK or checksum"
    );
    let receipt = fs::read_to_string(out.join(ipa_sum))?;
    ensure!(
        receipt
            .get(..64)
            .is_some_and(|sha| lower_hex(sha, 64) && receipt == checksum(sha, &names.ipa)),
        "invalid iOS checksum"
    );
    Ok(())
}
