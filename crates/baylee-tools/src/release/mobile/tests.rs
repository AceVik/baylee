use super::*;
use crate::release::profile::assets;
use serde_json::{Value, json};
use std::path::PathBuf;

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const VERSION: &str = "0.4.0-beta.o1";
const APK: &str = "Baylee-0.4.0-beta.o1-arm64.apk";
const IPA: &str = "Baylee-0.4.0-beta.o1-arm64.ipa";
const APP: &[u8] = b"Android build";

fn handoff(root: &Path) -> Result<(PathBuf, PathBuf)> {
    let input = root.join("mobile-input");
    let out = root.join("out");
    fs::create_dir(&input)?;
    fs::create_dir(&out)?;
    let apk = input.join(format!("mobile-android-{COMMIT}.apk"));
    fs::write(&apk, APP)?;
    for (platform, sha) in [("android", digest(&apk)?), ("ios", "b".repeat(64))] {
        let record = json!({
            "schema": 1,
            "commit": COMMIT,
            "platform": platform,
            "version": VERSION,
            "build": 123,
            "sha256": sha,
            "profile_sha256": "c".repeat(64),
            "functions": 50_000,
            "unmatched": 2500,
            "bytes": APP.len(),
        });
        fs::write(
            input.join(format!("mobile-{platform}-{COMMIT}.json")),
            record.to_string(),
        )?;
    }
    Ok((input, out))
}

#[test]
fn publishes_only_the_verified_apk_and_both_checksums() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let (input, out) = handoff(dir.path())?;
    let notes = stage(&input, &out, COMMIT, VERSION)?;
    assert_eq!(fs::read_dir(&out)?.count(), 3);
    assert_eq!(fs::read(out.join(APK))?, APP);
    let android = digest(&out.join(APK))?;
    let ios = "b".repeat(64);
    for (name, sha) in [(APK, android), (IPA, ios)] {
        assert_eq!(
            fs::read_to_string(out.join(format!("{name}.sha256")))?,
            format!("{sha}  {name}\n")
        );
        assert!(notes.contains(&sha));
        assert!(notes.contains(&format!("releases/download/v{VERSION}/{name}.sha256)")));
    }
    assert!(notes.contains(&format!("releases/download/v{VERSION}/{APK})")));
    assert!(notes.contains("registered testers") && notes.contains("project owner"));
    assert!(!notes.contains(&format!("/{IPA})")) && !notes.contains(&"c".repeat(64)));
    assert!(!notes.contains(COMMIT));
    assert!(stage(&input, &out, COMMIT, VERSION).is_err());
    // Even if private files are later copied into out, none can be listed.
    for name in [
        IPA,
        "mobile-android-example.json",
        "mobile-ios-example.json",
        "mobile-android-example.apk",
        "mobile-ios-example.profdata",
        "client-aarch64-apple-ios-example.profdata.sha256",
        "client-aarch64-linux-android-example.profdata",
        "other.ipa.sha256",
        "other.apk.sha256",
        "private.ipa.sig",
        "mobile-build.zip",
    ] {
        fs::write(out.join(name), b"private")?;
    }
    assert_eq!(
        assets(&out, "out")?,
        format!("out/{APK}\nout/{APK}.sha256\nout/{IPA}.sha256\n")
    );
    Ok(())
}

#[test]
fn rejects_invalid_provenance_and_profile_coverage_before_staging() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let (input, out) = handoff(dir.path())?;
    let path = input.join(format!("mobile-ios-{COMMIT}.json"));
    let valid: Value = serde_json::from_slice(&fs::read(&path)?)?;
    for (field, invalid) in [
        ("schema", json!(2)),
        ("commit", json!("a".repeat(40))),
        ("platform", json!("android")),
        ("version", json!("0.4.0-beta.o2")),
        ("build", json!(124)),
        ("build", json!(0)),
        ("build", json!(u64::MAX)),
        ("functions", json!(49_999)),
        ("unmatched", json!(2501)),
        ("unmatched", json!(usize::MAX)),
        ("bytes", json!(0)),
        ("sha256", json!("B".repeat(64))),
        ("sha256", json!("b".repeat(63))),
        ("profile_sha256", json!("g".repeat(64))),
        ("device_ids", json!(["private"])),
    ] {
        let mut record = valid.clone();
        record[field] = invalid;
        fs::write(&path, record.to_string())?;
        assert!(stage(&input, &out, COMMIT, VERSION).is_err(), "{field}");
        assert_eq!(fs::read_dir(&out)?.count(), 0);
    }
    Ok(())
}

#[test]
fn rejects_unsafe_arguments_extra_inputs_and_changed_apks() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let (input, out) = handoff(dir.path())?;
    assert!(stage(&input, &out, &COMMIT.to_ascii_uppercase(), VERSION).is_err());
    assert!(stage(&input, &out, &COMMIT[..12], VERSION).is_err());
    assert!(stage(&input, &out, COMMIT, "../private").is_err());
    fs::write(input.join(IPA), b"private")?;
    assert!(stage(&input, &out, COMMIT, VERSION).is_err());
    fs::remove_file(input.join(IPA))?;
    let app = input.join(format!("mobile-android-{COMMIT}.apk"));
    fs::write(&app, vec![0; APP.len()])?;
    assert!(stage(&input, &out, COMMIT, VERSION).is_err());
    fs::remove_file(&app)?;
    assert!(stage(&input, &out, COMMIT, VERSION).is_err());
    assert_eq!(fs::read_dir(&out)?.count(), 0);
    Ok(())
}

#[cfg(unix)]
#[test]
fn handoff_does_not_follow_links() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let (input, out) = handoff(dir.path())?;
    let app = input.join(format!("mobile-android-{COMMIT}.apk"));
    let other = dir.path().join("elsewhere");
    fs::rename(&app, &other)?;
    std::os::unix::fs::symlink(other, app)?;
    assert!(stage(&input, &out, COMMIT, VERSION).is_err());
    Ok(())
}

#[test]
fn permits_desktop_only_but_never_a_partial_or_inconsistent_mobile_release() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let (input, out) = handoff(dir.path())?;
    let desktop = "Baylee-0.4.0-beta.o1-aarch64.dmg";
    fs::write(out.join(desktop), b"desktop")?;
    assert_eq!(assets(&out, "out")?, format!("out/{desktop}\n"));
    stage(&input, &out, COMMIT, VERSION)?;
    assert_eq!(assets(&out, "out")?.lines().count(), 4);
    fs::write(out.join(APK), b"tampered")?;
    assert!(assets(&out, "out").is_err());
    fs::write(out.join(APK), APP)?;
    let receipt = out.join(format!("{IPA}.sha256"));
    fs::write(&receipt, b"wrong receipt")?;
    assert!(assets(&out, "out").is_err());
    let other = out.join("Baylee-0.4.0-beta.o2-arm64.ipa.sha256");
    fs::rename(receipt, &other)?;
    assert!(assets(&out, "out").is_err());
    fs::remove_file(other)?;
    assert!(assets(&out, "out").is_err());
    Ok(())
}
