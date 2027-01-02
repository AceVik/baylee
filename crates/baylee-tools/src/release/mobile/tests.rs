use super::*;
use crate::release::profile::assets;
use serde_json::{Value, json};
use std::path::PathBuf;

mod by_workflow;

/// [`super::stage`] with the certificate the owner's step printed, and an
/// APK that one signed.
fn stage(input: &Path, out: &Path, commit: &str, version: &str) -> Result<String> {
    let signer = |_: &Path| Ok("d".repeat(64));
    super::stage(input, out, commit, version, &"d".repeat(64), &signer)
}

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const VERSION: &str = "0.4.4-beta.o1";
const APK: &str = "Baylee-0.4.4-beta.o1-android-arm64-test.apk";
const APP: &[u8] = b"Android build";

fn handoff(root: &Path) -> Result<(PathBuf, PathBuf)> {
    let input = root.join("android-input");
    let out = root.join("out");
    fs::create_dir(&input)?;
    fs::create_dir(&out)?;
    let apk = input.join(format!("mobile-android-{COMMIT}.apk"));
    fs::write(&apk, APP)?;
    let record = json!({
        "schema": 2,
        "commit": COMMIT,
        "platform": "android",
        "version": VERSION,
        "build": 404_001,
        "sha256": digest(&apk)?,
        "certificate_sha256": "d".repeat(64),
        "profile_sha256": "c".repeat(64),
        "functions": 50_000,
        "unmatched": 2500,
        "bytes": APP.len(),
    });
    fs::write(
        input.join(format!("mobile-android-{COMMIT}.json")),
        record.to_string(),
    )?;
    Ok((input, out))
}

/// The name the website links, the client looks for and the signer signs.
#[test]
fn publishes_only_the_verified_apk_and_its_checksum() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let (input, out) = handoff(dir.path())?;
    let notes = stage(&input, &out, COMMIT, VERSION)?;
    assert_eq!(fs::read_dir(&out)?.count(), 3);
    assert_eq!(fs::read(out.join(APK))?, APP);
    let sha = digest(&out.join(APK))?;
    assert_eq!(
        fs::read_to_string(out.join(format!("{APK}.sha256")))?,
        format!("{sha}  {APK}\n")
    );
    let says: serde_json::Value = serde_json::from_slice(&fs::read(out.join(MANIFEST))?)?;
    assert_eq!(
        says,
        json!({"repository": "AceVik/baylee", "commit": COMMIT, "version": VERSION,
            "archive": APK, "sha256": sha})
    );
    assert_eq!(APK, format!("Baylee-{VERSION}-android-arm64-test.apk"));
    assert!(notes.contains(NOTICE) && notes.contains(&sha) && notes.contains(&"d".repeat(64)));
    assert!(notes.contains(&format!("releases/download/android/v{VERSION}/{APK})")));
    assert!(notes.contains(&format!("releases/tag/v{VERSION})")));
    assert!(!notes.contains(COMMIT) && !notes.contains(&"c".repeat(64)));
    assert!(stage(&input, &out, COMMIT, VERSION).is_err(), "never twice");
    // A tag never publishes it, nor anything of the private handoff.
    for name in ["mobile-android-example.json", "private.ipa"] {
        fs::write(out.join(name), b"private")?;
    }
    let desktop = format!("Baylee-{VERSION}-aarch64.dmg");
    fs::write(out.join(&desktop), b"desktop")?;
    assert_eq!(assets(&out, "out")?, format!("out/{desktop}\n"));
    Ok(())
}

#[test]
fn rejects_invalid_provenance_and_profile_coverage_before_staging() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let (input, out) = handoff(dir.path())?;
    let path = input.join(format!("mobile-android-{COMMIT}.json"));
    let valid: Value = serde_json::from_slice(&fs::read(&path)?)?;
    for (field, invalid) in [
        ("schema", json!(1)),
        ("commit", json!("a".repeat(40))),
        ("platform", json!("ios")),
        ("version", json!("0.4.4-beta.o2")),
        ("build", json!(404_002)),
        ("build", json!(0)),
        ("build", json!(u64::MAX)),
        ("functions", json!(49_999)),
        ("unmatched", json!(2501)),
        ("unmatched", json!(usize::MAX)),
        ("bytes", json!(0)),
        ("sha256", json!("B".repeat(64))),
        ("sha256", json!("b".repeat(63))),
        ("certificate_sha256", json!("")),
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
    let extra = input.join("other.apk");
    fs::write(&extra, b"private")?;
    assert!(stage(&input, &out, COMMIT, VERSION).is_err());
    fs::remove_file(extra)?;
    let app = input.join(format!("mobile-android-{COMMIT}.apk"));
    fs::write(&app, vec![0; APP.len()])?;
    assert!(stage(&input, &out, COMMIT, VERSION).is_err());
    fs::remove_file(&app)?;
    assert!(stage(&input, &out, COMMIT, VERSION).is_err());
    assert_eq!(fs::read_dir(&out)?.count(), 0);
    Ok(())
}

/// A package is taken only with the certificate the owner's step printed:
/// not when its record names another, not when the APK itself is signed by
/// another whatever its record says, and not when nobody can read its signer.
#[test]
fn a_package_of_another_signer_is_refused() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let (input, out) = handoff(dir.path())?;
    let ours = "d".repeat(64);
    let other = "e".repeat(64);
    let signed = |by: &'static str| move |_: &Path| Ok(by.repeat(64));
    let take = |certificate: &str, signer: &dyn Fn(&Path) -> Result<String>| {
        super::stage(&input, &out, COMMIT, VERSION, certificate, signer)
    };
    assert!(take(&other, &signed("e")).is_err(), "the record's");
    assert!(take(&ours, &signed("e")).is_err(), "the APK's own");
    assert!(take(&ours, &|_| anyhow::bail!("unsigned")).is_err());
    assert!(take("", &signed("d")).is_err());
    assert_eq!(fs::read_dir(&out)?.count(), 0, "nothing is left behind");
    assert!(take(&ours, &signed("d")).is_ok());
    Ok(())
}

/// The certificate is the repository's: left out it is taken from here, and
/// whoever names another is refused.
#[test]
fn another_certificate_than_the_pinned_one_is_refused() {
    assert!(lower_hex(CERTIFICATE, 64));
    assert_eq!(certificate("").unwrap(), CERTIFICATE);
    assert_eq!(certificate(CERTIFICATE).unwrap(), CERTIFICATE);
    for other in ["d".repeat(64), CERTIFICATE.to_uppercase(), " ".into()] {
        assert!(certificate(&other).is_err(), "{other:?}");
    }
}

#[test]
fn a_report_names_one_certificate_or_none() {
    let line = |n: u32, hex: &str| {
        format!(
            "Signer #{n} certificate DN: CN=x\nSigner #{n} certificate SHA-256 digest: {}\nSigner #{n} certificate SHA-1 digest: {}\n",
            hex.repeat(64),
            hex.repeat(40)
        )
    };
    assert_eq!(certificate_of(&line(1, "a")).unwrap(), "a".repeat(64));
    assert!(certificate_of(&(line(1, "a") + &line(2, "b"))).is_err());
    assert!(certificate_of("").is_err());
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

/// The release's notes and the client's own badge say the same words.
#[test]
fn the_notes_and_the_client_say_the_same_about_the_test_version() {
    let english = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../baylee-client-core/locales/en/interface/shell-session.ftl"),
    )
    .unwrap();
    assert!(english.contains(&format!("\nTestVersionNotice = {NOTICE}\n")));
}

/// A tag never waits for the Android package and never carries it; the
/// workflow that publishes it later runs at the tag alone, reads the draft in
/// a job that compiles nothing, compiles where no token or secret is, signs
/// and publishes where nothing is compiled, changes no release that is out
/// and checks what it uploaded. The Android key has a job of its own, which
/// a package signed by hand skips without taking the later jobs with it.
#[test]
fn the_android_package_has_a_release_of_its_own_and_holds_no_tag_up() {
    let workflows = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let release = fs::read_to_string(workflows.join("release.yml")).unwrap();
    for word in [
        "MOBILE_RELEASE",
        "mobile-input",
        "android-assets",
        ".apk",
        ".ipa",
    ] {
        assert!(!release.contains(word), "release.yml names {word}");
    }
    let android = fs::read_to_string(workflows.join("android.yml")).unwrap();
    let code = android
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        code.contains("\non:\n  workflow_dispatch:\n    inputs:\n") && !code.contains("  push:"),
        "by hand only"
    );
    let job = |id: &str| -> String {
        let (_, rest) = code.split_once(&format!("\n  {id}:\n")).expect(id);
        rest.split("\n\n  ").next().unwrap().to_owned()
    };
    let (input, package) = (job("input"), job("package"));
    let (key, sign, publish) = (job("android-sign"), job("sign"), job("publish"));
    assert!(input.contains("if: startsWith(github.ref, 'refs/tags/v')"));
    assert!(input.contains("commits/$GITHUB_REF\"") && input.contains("$GITHUB_REPOSITORY_OWNER"));
    assert!(key.contains(
        "if: startsWith(github.ref, 'refs/tags/v') && needs.input.outputs.signed == 'false'"
    ));
    assert!(key.contains("environment: mobile-release") && key.contains("permissions: {}"));
    for (held, needs) in [
        (
            &package,
            "needs.input.result == 'success' && (needs.input.outputs.signed == 'true' || \
             needs.android-sign.result == 'success')",
        ),
        (&sign, "needs.package.result == 'success'"),
        (&publish, "needs.sign.result == 'success'"),
    ] {
        let condition = format!("\n    if: ${{{{ !cancelled() && {needs} }}}}\n");
        assert!(held.contains(&condition), "{condition} in {held}");
    }
    assert!(package.contains(
        "release android-assets android-input out \"$(git rev-parse HEAD)\" \"$version\" \"$CERTIFICATE\""
    ));
    assert!(sign.contains("environment: release") && sign.contains("sign release out"));
    for (name, held) in [
        ("input", &input),
        ("android-sign", &key),
        ("sign", &sign),
        ("publish", &publish),
    ] {
        for compiles in ["cargo ", "rust-toolchain", "actions/checkout"] {
            assert!(!held.contains(compiles), "{compiles} in {name}");
        }
    }
    // Each secret of the Android key is in one step of one job, and the
    // keystore is gone before an action runs after it.
    assert_eq!(code.matches("secrets.BAYLEE_ANDROID_").count(), 2);
    let steps: Vec<_> = key.split("\n      - ").skip(1).collect();
    let at = |what: &str| {
        let found: Vec<_> = (0..steps.len())
            .filter(|&i| steps[i].contains(what))
            .collect();
        assert_eq!(found.len(), 1, "one step holds {what}");
        found[0]
    };
    let keystore = at("KEYSTORE: ${{ secrets.BAYLEE_ANDROID_KEYSTORE }}");
    let password = at("STORE_PASSWORD: ${{ secrets.BAYLEE_ANDROID_STORE_PASSWORD }}");
    let removal = at("if: always()\n        run: rm -f \"$RUNNER_TEMP/baylee-release.p12\"");
    assert_eq!((password, removal), (keystore + 1, keystore + 2));
    assert_eq!(at("actions/download-artifact@"), 0);
    assert_eq!(at("actions/upload-artifact@"), steps.len() - 1);
    assert_eq!(key.matches("uses: ").count(), 2);
    for line in code.lines().filter(|line| line.contains("uses: ")) {
        let pinned = line.split_once('@').expect(line).1;
        assert!(lower_hex(&pinned[..40], 40), "{line}");
    }
    assert!(!package.contains("secrets.") && !package.contains("contents: write"));
    assert!(!sign.contains("contents: write"));
    assert!(!publish.contains("secrets."));
    for changes in ["release upload", "release edit", "delete-asset"] {
        assert!(!code.contains(changes), "{changes} changes a release");
    }
    let own = baylee_update::release::android_tag(&Version::parse("1.2.3").unwrap());
    assert_eq!(own, "android/v1.2.3");
    assert!(publish.contains("release=\"android/$GITHUB_REF_NAME\""));
    assert!(publish.contains("sha256sum --check") && publish.contains("cmp \"out/$file\""));
    for ios in ["ios", "IOS", ".ipa"] {
        assert!(!code.contains(ios), "{ios}");
    }
}

/// Every Rust change is checked for Android, so the client cannot stop
/// compiling there unseen, and no tag waits for that check.
#[test]
fn ci_checks_that_the_client_compiles_for_android() {
    let ci = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml");
    let ci = fs::read_to_string(ci).unwrap();
    let job = ci.split_once("\n  android:\n").expect("the job").1;
    let job = job.split("\n\n").next().unwrap();
    assert!(job.contains("if: needs.changes.outputs.rust == 'true'"));
    assert!(job.contains(
        "cargo check --locked -p baylee-client-android --lib --target aarch64-linux-android"
    ));
    assert!(!crate::release::policy::REQUIRED_JOBS.contains(&"android"));
}

/// The publishing step itself, run against a release that is a directory: it
/// makes one with the three files and its notes, may be repeated, clears away
/// what a run left that broke off, and refuses a release that is out with
/// another file, changing nothing.
#[cfg(unix)]
#[test]
fn the_publishing_step_makes_one_whole_release_and_changes_none() {
    use std::os::unix::fs::PermissionsExt as _;
    let script = by_workflow::script("Publish the package and check what arrived");

    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name);
    for sub in ["bin", "out"] {
        fs::create_dir(path(sub)).unwrap();
    }
    let program = |name: &str, text: &str| {
        let file = path("bin").join(name);
        fs::write(&file, text).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    };
    program(
        "gh",
        r#"#!/bin/sh
set -e
if [ "$1" = api ]; then
  [ "$2" = "repos/$GH_REPO/commits/refs/tags/android/$GITHUB_REF_NAME" ] || exit 9
  cat ../tag 2>/dev/null || { echo '{"message":"No commit found"}'; exit 1; }
  exit
fi
if [ "$2 $3" = "view $GITHUB_REF_NAME" ]; then
  [ -e ../version ] && echo false
  exit
fi
echo "$*" >> ../calls
[ "$3" = "android/$GITHUB_REF_NAME" ] || exit 9
case "$2" in
  view) [ -d ../release ] || exit 1; if [ -e ../draft ]; then echo true; else echo false; fi ;;
  delete) rm ../draft; rm -r ../release ;;
  create) mkdir ../release; shift 3
    while [ "$1" != --verify-tag ]; do cp "$1" ../release/; shift; done ;;
  download) mkdir -p "$7"; cp "../release/$5" "$7/" ;;
  *) exit 9 ;;
esac
"#,
    );
    program(
        "sha256sum",
        "#!/bin/sh\n[ \"$1\" = --check ] || exit 9\nexec shasum -a 256 --check \"$2\"\n",
    );
    fs::write(path("out").join(APK), APP).unwrap();
    let sum = checksum(&digest(&path("out").join(APK)).unwrap(), APK);
    fs::write(path("out").join(format!("{APK}.sha256")), sum).unwrap();
    let signature = path("out").join(format!("{APK}.sig"));
    let run = |round: &str| {
        let work = path(round);
        fs::create_dir(&work).unwrap();
        std::os::unix::fs::symlink(path("out"), work.join("out")).unwrap();
        let search = format!(
            "{}:{}",
            path("bin").display(),
            std::env::var("PATH").unwrap()
        );
        let _ = fs::remove_file(path("calls"));
        std::process::Command::new("bash")
            .args(["-e", "-c", &script])
            .current_dir(work)
            .env("PATH", search)
            .env("GITHUB_REF_NAME", format!("v{VERSION}"))
            .env("GITHUB_SHA", COMMIT)
            .env("GH_REPO", "AceVik/baylee")
            .status()
            .unwrap()
            .success()
    };
    let there = || fs::read_dir(path("release")).map_or(0, Iterator::count);
    let calls = || fs::read_to_string(path("calls")).unwrap_or_default();
    assert!(!run("unsigned"), "a missing signature stops it");
    assert_eq!((there(), calls()), (0, String::new()));
    fs::write(signature, b"signature").unwrap();
    assert!(!run("early"), "the version's release is not out");
    assert_eq!((there(), calls()), (0, String::new()));
    fs::write(path("version"), "").unwrap();
    assert!(!run("no tag"), "the owner has not pushed its tag");
    fs::write(path("tag"), "b".repeat(40)).unwrap();
    assert!(!run("other tag"), "its tag names another commit");
    assert_eq!((there(), calls()), (0, String::new()));
    fs::write(path("tag"), COMMIT).unwrap();
    assert!(run("first"));
    assert_eq!(there(), 3);
    assert_eq!(calls().matches("release create").count(), 1);
    assert!(calls().contains(&format!(
        "--verify-tag --prerelease --latest=false --title Baylee {VERSION} for Android \
         (test version) --notes-file android-notes.md\n"
    )));
    assert!(run("again"), "the same three files");
    assert!(!calls().contains("create") && !calls().contains("delete"));

    // Nobody has seen a draft: it goes, and a whole release comes.
    fs::write(path("draft"), "").unwrap();
    fs::remove_file(path("release").join(APK)).unwrap();
    assert!(run("after one that broke off"));
    assert_eq!(there(), 3);
    assert!(!path("draft").exists());

    fs::write(path("release").join(APK), b"another build").unwrap();
    assert!(!run("other"), "another package is out");
    assert!(!calls().contains("create") && !calls().contains("delete"));
    assert_eq!(
        fs::read(path("release").join(APK)).unwrap(),
        b"another build"
    );
}
