//! Private operator side of the mobile handoff. No directory uploads.
use super::{Names, digest, lower_hex, record, stage};
use crate::release::policy;
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const DRAFT: &str = "client-profiles";
const REPOSITORY: &str = "AceVik/baylee";
/// Whether a release carries the mobile packages: `release.yml`'s
/// `MOBILE_RELEASE`, which a test holds to this value. Off for
/// 0.4.0-beta.o1, which ships desktop only (owner, 15.12.2026): iOS signing
/// is not set up yet, and Android follows together with it.
const MOBILE_RELEASE: bool = false;
const DESKTOP: [&str; 3] = [
    "aarch64-apple-darwin",
    "x86_64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
];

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

fn files(sha: &str) -> [String; 3] {
    [
        format!("mobile-android-{sha}.apk"),
        format!("mobile-android-{sha}.json"),
        format!("mobile-ios-{sha}.json"),
    ]
}

fn stage_private(directory: &Path, sha: &str, version: &str, work: &Path) -> Result<[PathBuf; 3]> {
    let names = Names::new(version)?;
    let ios = directory.join("ios");
    let ipa = ios.join(names.ipa);
    let meta = ipa
        .symlink_metadata()
        .context("missing private iOS archive")?;
    let ios_record = record(&ios, "ios", sha, version)?;
    ensure!(
        meta.is_file() && meta.len() == ios_record.bytes && digest(&ipa)? == ios_record.sha256,
        "private IPA differs from iOS build record"
    );
    let input = work.join("input");
    fs::create_dir(&input)?;
    let paths = files(sha).map(|name| input.join(name));
    for (path, platform) in paths.iter().zip(["android", "android", "ios"]) {
        let src = directory
            .join(platform)
            .join(path.file_name().context("package name")?);
        ensure!(src.symlink_metadata()?.is_file(), "invalid handoff input");
        fs::copy(src, path)?;
    }
    stage(&input, &work.join("verify"), sha, version)?;
    Ok(paths)
}

pub(in crate::release) fn upload(directory: &Path) -> Result<()> {
    let sha = head()?;
    let work = tempfile::tempdir()?;
    let paths = stage_private(&directory.join(&sha), &sha, VERSION, work.path())?;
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
        "uploading the mobile handoff failed"
    );
    Ok(())
}

fn require_assets(draft: &Value, sha: &str, mobile: bool) -> Result<()> {
    let assets = draft["assets"].as_array().context("missing draft assets")?;
    let targets = DESKTOP.map(|target| format!("client-{target}-{sha}.profdata"));
    let mobile = if mobile {
        files(sha).to_vec()
    } else {
        Vec::new()
    };
    let missing: Vec<_> = targets
        .into_iter()
        .chain(mobile)
        .filter(|name| {
            !assets.iter().any(|a| {
                a["name"] == name.as_str()
                    && a["size"].as_u64().unwrap_or_default() > 0
                    && a["state"] == "uploaded"
            })
        })
        .collect();
    ensure!(
        missing.is_empty(),
        "missing release inputs: {}",
        missing.join(", ")
    );
    Ok(())
}

pub(in crate::release) fn preflight() -> Result<()> {
    let sha = head()?;
    let identity = policy::Identity {
        repository: REPOSITORY.into(),
        commit: sha.clone(),
    };
    let run = policy::resolve(&identity, &mut policy::gh)?;
    require_assets(&draft()?, &sha, MOBILE_RELEASE)?;
    if !MOBILE_RELEASE {
        println!(
            "Verified main CI {run} and desktop profile inventory for {sha} ({VERSION}); \
             mobile packages are off (MOBILE_RELEASE)"
        );
        return Ok(());
    }
    let work = tempfile::tempdir()?;
    let input = work.path().join("input");
    let mut download = release("download");
    for name in files(&sha) {
        download.arg("--pattern").arg(name);
    }
    ensure!(
        download.arg("--dir").arg(&input).status()?.success(),
        "downloading mobile inputs failed"
    );
    stage(&input, &work.path().join("verify"), &sha, VERSION)?;
    println!(
        "Verified main CI {run}, desktop profile inventory and mobile packages for {sha} ({VERSION})"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn preflight_rejects_empty_stale_and_partial_sets() {
        let sha = "a".repeat(40);
        let mut assets: Vec<_> = DESKTOP
            .map(|t| format!("client-{t}-{sha}.profdata"))
            .into_iter()
            .chain(files(&sha))
            .map(|name| json!({"name":name,"size":9,"state":"uploaded"}))
            .collect();
        assert!(require_assets(&json!({"assets":assets}), &sha, true).is_ok());
        assert!(require_assets(&json!({"assets":assets}), &"b".repeat(40), true).is_err());
        assets[0]["size"] = json!(0);
        assert!(require_assets(&json!({"assets":assets}), &sha, true).is_err());
        assets[0]["size"] = json!(1);
        assets.pop();
        assert!(require_assets(&json!({"assets":assets}), &sha, true).is_err());
        // Without the mobile packages, the three desktop profiles are the set.
        assets.truncate(DESKTOP.len());
        assert!(require_assets(&json!({"assets":assets}), &sha, false).is_ok());
        assets.pop();
        assert!(require_assets(&json!({"assets":assets}), &sha, false).is_err());
    }

    #[test]
    fn preflight_and_the_release_workflow_share_the_mobile_switch() {
        let release = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.github/workflows/release.yml");
        let release = fs::read_to_string(release).unwrap();
        let value = release
            .lines()
            .find_map(|line| line.strip_prefix("  MOBILE_RELEASE: "))
            .expect("release.yml sets MOBILE_RELEASE");
        let expected = if MOBILE_RELEASE { "'on'" } else { "'off'" };
        assert_eq!(
            value.trim(),
            expected,
            "quoted, and the same as preflight's"
        );
        assert_eq!(
            release.matches("&& env.MOBILE_RELEASE == 'on'").count(),
            4,
            "every mobile step asks the switch"
        );
    }
}
