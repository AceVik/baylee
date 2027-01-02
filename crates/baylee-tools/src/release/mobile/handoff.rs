//! Private operator side of the Android handoff, and the release preflight.
//! No directory uploads.
use super::{CERTIFICATE, digest, files, lower_hex, record, recorded, stage, unsigned_files};
use crate::release::policy;
use anyhow::{Context, Result, ensure};
use baylee_update::Version;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const DRAFT: &str = "client-profiles";
const REPOSITORY: &str = "AceVik/baylee";

/// Whether a tag ships clients built from their commit's profiles, and
/// whether it ships the server package: `release.yml`'s `CLIENT_PROFILES`
/// and `SERVER_PACKAGES` (and `ci.yml`'s, which build them at the version
/// commit), held to these values by a test. The Android package is no part
/// of a tag (`android.yml`), so nothing here asks for it.
const CLIENT_PROFILES: bool = true;
const SERVER_PACKAGES: bool = true;

fn head() -> Result<String> {
    let output = Command::new("git").args(["rev-parse", "HEAD"]).output()?;
    let sha = String::from_utf8(output.stdout)?.trim().to_owned();
    ensure!(
        output.status.success() && lower_hex(&sha, 40),
        "invalid release HEAD"
    );
    if let Ok(expected) = std::env::var("GITHUB_SHA") {
        ensure!(expected == sha, "unexpected checkout for workflow");
    }
    Ok(sha)
}

fn release(action: &str) -> Command {
    let mut cmd = Command::new("gh");
    cmd.args(["release", action, DRAFT, "--repo", REPOSITORY]);
    cmd
}

fn draft() -> Result<Value> {
    let output = release("view")
        .args(["--json", "isDraft,assets"])
        .output()?;
    ensure!(
        output.status.success(),
        "cannot read the private client-profiles draft"
    );
    let draft: Value = serde_json::from_slice(&output.stdout)?;
    ensure!(draft["isDraft"] == true, "client-profiles must be a draft");
    Ok(draft)
}

/// Copies a build's two files under the names the draft has for them.
fn copied(sources: &[PathBuf; 2], names: [String; 2], to: &Path) -> Result<[PathBuf; 2]> {
    fs::create_dir(to)?;
    let paths = names.map(|name| to.join(name));
    for (src, path) in sources.iter().zip(&paths) {
        ensure!(
            src.symlink_metadata()
                .with_context(|| format!("no Android build at {}", src.display()))?
                .is_file(),
            "invalid handoff input"
        );
        fs::copy(src, path)?;
    }
    Ok(paths)
}

/// The signed build's two files in `<directory>/android`, copied and checked
/// as `android.yml` will check them.
fn stage_signed(directory: &Path, sha: &str, version: &str, work: &Path) -> Result<[PathBuf; 2]> {
    let input = work.join("input");
    let place = directory.join("android");
    let sources = files(sha).map(|name| place.join(name));
    let paths = copied(&sources, files(sha), &input)?;
    // The signing step wrote into the record who signed this APK, and
    // verified it, a moment ago.
    let record: Value = serde_json::from_slice(&fs::read(&paths[1])?)?;
    let signer = |_: &Path| {
        let certificate = record["certificate_sha256"].as_str();
        Ok(certificate.context("no certificate")?.to_owned())
    };
    let out = work.join("verify");
    stage(&input, &out, sha, version, CERTIFICATE, &signer)?;
    Ok(paths)
}

/// The unsigned build's two files in `<directory>/android-unsigned`, copied
/// and checked as far as a package without a signature can be.
fn stage_unsigned(directory: &Path, sha: &str, version: &str, work: &Path) -> Result<[PathBuf; 2]> {
    let place = directory.join("android-unsigned");
    let [_, json] = files(sha);
    let sources = [place.join("unsigned.apk"), place.join(json)];
    let paths = copied(&sources, unsigned_files(sha), &work.join("input"))?;
    let version = Version::parse(version).context("invalid release version")?;
    let record = record(&paths[1], sha, &version)?;
    ensure!(
        record.certificate_sha256.is_none(),
        "the record of an unsigned package names a certificate"
    );
    recorded(&paths[0], &record)?;
    Ok(paths)
}

/// Sends the APK the owner signed and its build record to the private draft:
/// the last thing `--sign` does.
pub(in crate::release) fn upload(directory: &Path) -> Result<()> {
    let sha = head()?;
    let work = tempfile::tempdir()?;
    put(stage_signed(
        &directory.join(&sha),
        &sha,
        VERSION,
        work.path(),
    )?)?;
    said("signed");
    Ok(())
}

/// Sends the unsigned APK and its build record to the private draft, where
/// `android.yml` takes them to sign: what `--send` does.
pub(in crate::release) fn send(directory: &Path) -> Result<()> {
    let sha = head()?;
    let work = tempfile::tempdir()?;
    put(stage_unsigned(
        &directory.join(&sha),
        &sha,
        VERSION,
        work.path(),
    )?)?;
    said("unsigned");
    Ok(())
}

fn said(kind: &str) {
    println!(
        "Done: the {kind} Android package of Baylee {VERSION} is in the private draft {DRAFT}.\n\
         Nothing is published yet. Once release v{VERSION} is out, this publishes it:\n\n\
         gh workflow run android.yml --repo {REPOSITORY} --ref v{VERSION}"
    );
}

/// Puts files into the private draft. One already there must be the same.
fn put(paths: [PathBuf; 2]) -> Result<()> {
    let existing = draft()?;
    let mut upload = release("upload");
    let mut changed = false;
    for path in paths {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .context("package name")?;
        if let Some(asset) = existing["assets"]
            .as_array()
            .context("missing draft assets")?
            .iter()
            .find(|a| a["name"] == name)
        {
            ensure!(
                asset["digest"] == format!("sha256:{}", digest(&path)?),
                "conflicting draft asset {name}"
            );
        } else {
            changed = true;
            upload.arg(path);
        }
    }
    ensure!(
        !changed || upload.status()?.success(),
        "uploading the Android handoff failed"
    );
    Ok(())
}

pub(in crate::release) fn preflight() -> Result<()> {
    let sha = head()?;
    let identity = policy::Identity {
        repository: REPOSITORY.into(),
        commit: sha.clone(),
    };
    // What the tag's `version` job asks: the version commit's release
    // packages, built from its profiles, every leg where its row may build.
    let run = policy::resolve_for(
        &identity,
        &mut policy::gh,
        policy::Evidence::Release {
            profiled: CLIENT_PROFILES,
        },
    )?;
    if SERVER_PACKAGES {
        policy::verify_run_for(&run, &identity, &mut policy::gh, policy::Evidence::Server)?;
    }
    println!(
        "Verified the version commit's release run {run} for {sha} ({VERSION}). The Android \
         package comes after the tag (android.yml) and holds nothing up. Push the version's \
         three tags together (docs/releasing/cut.md)."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The switches preflight reads are the release workflow's, and the
    /// version commit's run builds by the same ones (`ci.yml`).
    #[test]
    fn preflight_and_both_workflows_share_the_profile_and_server_switches() {
        let workflows =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
        for workflow in ["release.yml", "ci.yml"] {
            let text = fs::read_to_string(workflows.join(workflow)).unwrap();
            for (switch, on) in [
                ("CLIENT_PROFILES", CLIENT_PROFILES),
                ("SERVER_PACKAGES", SERVER_PACKAGES),
            ] {
                let value = text
                    .lines()
                    .find_map(|line| line.strip_prefix(&format!("  {switch}: ")))
                    .unwrap_or_else(|| panic!("{workflow} sets {switch}"));
                assert_eq!(
                    value.trim(),
                    if on { "'on'" } else { "'off'" },
                    "{workflow}'s {switch}: quoted, and preflight's"
                );
            }
        }
    }
}
