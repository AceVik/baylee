//! `baylee-update-sign release`, the release workflow's signing step,
//! run as the workflow runs it: with the real signer binary, a test key in
//! the secret's place, and GitHub's `GITHUB_REF_TYPE`. It signs every
//! archive and nothing else, only packages whose manifest names the version
//! and commit it signs for, fails a tag without the secret, and fails when
//! the secret is not a key the client trusts. And `release.yml` runs it
//! before it publishes.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use baylee_update::sign::{self, SigningKey};
use serde_json::json;
use sha2::{Digest as _, Sha256};
use std::path::{Path, PathBuf};
use std::process::Output;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf()
}

fn scratch(tag: &str) -> PathBuf {
    static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "baylee-sign-script-{tag}-{}-{}",
        std::process::id(),
        RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

const VERSION: &str = "0.1.0-beta.3";
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// The manifest of the package `archive`, as `cargo tools release` writes it.
fn manifest(archive: &Path, label: &str, profile: Option<&str>, installers: &[&str]) {
    let hash = |path: &Path| sign::hex_of(&Sha256::digest(std::fs::read(path).unwrap()));
    let name = archive.file_name().unwrap().to_str().unwrap();
    let mut data = json!({
        "schema": 3, "repository": "AceVik/baylee", "commit": COMMIT, "version": VERSION,
        "target": label, "run_id": "7", "archive": name, "sha256": hash(archive),
        "installers": {},
    });
    for name in installers {
        data["installers"][name] = hash(&archive.with_file_name(name)).into();
    }
    if let Some(profile) = profile {
        data["profile"] = profile.into();
    }
    let path = archive.with_file_name(format!("{label}.manifest.json"));
    std::fs::write(path, data.to_string()).unwrap();
}

/// What `actions/download-artifact` leaves in `out/`: seven archives, each
/// with its `.sha256` and its manifest, and an installer.
fn release_dir(tag: &str) -> (PathBuf, Vec<PathBuf>) {
    let dir = scratch(tag);
    let mut archives = Vec::new();
    // The Android package, which `android.yml` signs the same way.
    let apk = dir.join("Baylee-0.1.0-beta.3-android-arm64-test.apk");
    std::fs::write(&apk, "apk").unwrap();
    manifest(&apk, "android-arm64-test", None, &[]);
    archives.push(apk);
    std::fs::write(dir.join(INSTALLER), "installer").unwrap();
    for target in [
        "x86_64-unknown-linux-gnu.tar.gz",
        "x86_64-unknown-linux-gnu-v2.tar.gz",
        "aarch64-unknown-linux-gnu.tar.gz",
        "x86_64-pc-windows-msvc.zip",
        "aarch64-pc-windows-msvc.zip",
        "aarch64-apple-darwin.zip",
    ] {
        let archive = dir.join(format!("baylee-client-0.1.0-beta.3-{target}"));
        std::fs::write(&archive, format!("archive for {target}")).unwrap();
        std::fs::write(format!("{}.sha256", archive.display()), "0000  whatever\n").unwrap();
        let label = target.trim_end_matches(".tar.gz").trim_end_matches(".zip");
        let installers: &[&str] = if label.contains("darwin") {
            &[INSTALLER]
        } else {
            &[]
        };
        manifest(&archive, label, Some("dist"), installers);
        archives.push(archive);
    }
    (dir, archives)
}

const SEED: [u8; 32] = [42; 32];

/// Published beside the Mac's archive and named by its manifest, not signed.
const INSTALLER: &str = "Baylee-0.1.0-beta.3-aarch64.dmg";

fn seed_text() -> String {
    STANDARD.encode(SEED)
}

fn public_text() -> String {
    sign::public_text(&SigningKey::from_bytes(&SEED).verifying_key())
}

/// Runs `release` on `dir` for this version and commit, at their tag, with
/// exactly the environment given.
fn run(dir: &Path, env: &[(&str, &str)]) -> Output {
    run_for(dir, VERSION, COMMIT, env)
}

fn run_for(dir: &Path, version: &str, commit: &str, env: &[(&str, &str)]) -> Output {
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_baylee-update-sign"));
    command.arg("release").arg(dir).env_clear();
    command.args(["--version", version, "--commit", commit]);
    command.env("GITHUB_REF_NAME", format!("v{VERSION}"));
    for (k, v) in env {
        command.env(k, v);
    }
    command.output().unwrap()
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn sigs(dir: &Path) -> Vec<String> {
    let mut sigs: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| Path::new(n).extension().is_some_and(|e| e == "sig"))
        .collect();
    sigs.sort();
    sigs
}

#[test]
fn a_tag_signs_every_archive_and_nothing_else() {
    let (dir, archives) = release_dir("tag");
    let out = run(
        &dir,
        &[
            ("GITHUB_REF_TYPE", "tag"),
            ("BAYLEE_UPDATE_SIGNING_KEY", &seed_text()),
            ("BAYLEE_UPDATE_VERIFY_KEY", &public_text()),
        ],
    );
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(sigs(&dir).len(), archives.len(), "{:?}", sigs(&dir));
    let key = SigningKey::from_bytes(&SEED).verifying_key();
    for archive in &archives {
        let sig = std::fs::read(format!("{}.sig", archive.display())).unwrap();
        let bytes = std::fs::read(archive).unwrap();
        assert_eq!(
            sign::verify(&bytes, &sig, &[key]),
            Ok(0),
            "{}",
            archive.display()
        );
    }
    // A checksum is not an archive.
    assert!(!sigs(&dir).iter().any(|s| s.contains(".sha256")));
    // The seed never reaches the log.
    assert!(!text(&out).contains(&seed_text()), "{}", text(&out));
}

/// Everything the workflow's own pattern gives the job `sign`, each artifact
/// with the files it holds in a release: the signer knows every archive among
/// them, and `notes` finds a signature beside each.
#[test]
fn the_signer_knows_every_archive_the_workflow_hands_it() {
    let read =
        |name: &str| std::fs::read_to_string(root().join(".github/workflows").join(name)).unwrap();
    let (release, packages) = (read("release.yml"), read("client-packages.yml"));
    let sign = release.split_once("\n  sign:\n").unwrap().1;
    let sign = sign.split_once("\n  notes:\n").unwrap().0;
    let mut patterns = sign
        .lines()
        .filter_map(|line| line.strip_prefix("          pattern: "));
    let prefix = patterns.next().unwrap().strip_suffix('*').unwrap();
    assert_eq!(patterns.next(), None);

    // The packages of the rows, their `-v2` archives and the installer.
    let (dir, _) = release_dir("handed");
    let mut taken = Vec::new();
    let both = format!("{release}{packages}");
    for step in both.split("\n      - ") {
        let field = |name: &str| {
            step.lines()
                .find_map(|line| line.strip_prefix(&format!("          {name}: ")))
        };
        let Some(name) = field("name").filter(|_| step.contains("actions/upload-artifact@")) else {
            continue;
        };
        if !name.starts_with(prefix) {
            continue;
        }
        let path = field("path").unwrap();
        match path {
            "out/*" | "legacy/*" => {}
            "client-profile/" => {
                let file = format!("client-aarch64-apple-darwin-{COMMIT}.profdata");
                std::fs::write(dir.join(file), "profile").unwrap();
            }
            "target/engine-component/*.zip" => {
                let key = "5".repeat(64);
                let file = format!("baylee-engine-local-aarch64-apple-darwin-{key}.zip");
                std::fs::write(dir.join(file), "component").unwrap();
            }
            _ => panic!("{name} is signed: say here what {path} holds in a release"),
        }
        taken.push(path);
    }
    let out = run(
        &dir,
        &[
            ("GITHUB_REF_TYPE", "tag"),
            ("BAYLEE_UPDATE_SIGNING_KEY", &seed_text()),
            ("BAYLEE_UPDATE_VERIFY_KEY", &public_text()),
        ],
    );
    assert!(out.status.success(), "{}", text(&out));
    for entry in std::fs::read_dir(&dir).unwrap() {
        let file = entry.unwrap().path().display().to_string();
        if [".zip", ".tar.gz"].iter().any(|ext| file.ends_with(ext)) {
            assert!(Path::new(&format!("{file}.sig")).exists(), "{file}");
        }
    }
    taken.sort_unstable();
    assert_eq!(taken, ["client-profile/", "legacy/*", "out/*"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_tag_without_the_secret_fails_and_signs_nothing() {
    let (dir, _) = release_dir("no-secret");
    let out = run(&dir, &[("GITHUB_REF_TYPE", "tag")]);
    assert!(!out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("BAYLEE_UPDATE_SIGNING_KEY is not set"));
    assert!(sigs(&dir).is_empty());
    // Set but empty, as GitHub passes a secret that does not exist.
    let out = run(
        &dir,
        &[
            ("GITHUB_REF_TYPE", "tag"),
            ("BAYLEE_UPDATE_SIGNING_KEY", ""),
        ],
    );
    assert!(!out.status.success(), "{}", text(&out));
    assert!(sigs(&dir).is_empty());
}

/// Signs nothing, and says why, unless the packages are of the version and
/// commit asked for and, on a tag, that tag's and built in `dist`.
#[test]
fn only_packages_of_this_version_and_commit_are_signed() {
    let seed = seed_text();
    let trusted = public_text();
    let on = |kind: &'static str| {
        [
            ("GITHUB_REF_TYPE", kind),
            ("BAYLEE_UPDATE_SIGNING_KEY", seed.as_str()),
            ("BAYLEE_UPDATE_VERIFY_KEY", trusted.as_str()),
        ]
    };
    let refused = |dir: &Path, out: &Output, why: &str| {
        assert!(!out.status.success(), "{why}: {}", text(out));
        assert!(text(out).contains(why), "{why}: {}", text(out));
        assert!(sigs(dir).is_empty(), "{why}: {:?}", sigs(dir));
    };
    let mac = "aarch64-apple-darwin.manifest.json";
    for (file, field, value, why) in [
        (mac, "commit", "f".repeat(40), "names the commit"),
        (mac, "version", "0.1.0-beta.2".into(), "names the version"),
        (mac, "repository", "a/fork".into(), "names the repository"),
        (mac, "archive", "other.zip".into(), "names the archive"),
        (mac, "sha256", "0".repeat(64), "is not the file"),
        (mac, "profile", "package-check".into(), "not built in dist"),
        (
            "x86_64-unknown-linux-gnu-v2.manifest.json",
            "commit",
            "f".repeat(40),
            "names the commit",
        ),
        (
            "android-arm64-test.manifest.json",
            "commit",
            "f".repeat(40),
            "names the commit",
        ),
    ] {
        let (dir, _) = release_dir("other");
        let path = dir.join(file);
        let mut data: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        data[field] = value.into();
        std::fs::write(&path, data.to_string()).unwrap();
        refused(&dir, &run(&dir, &on("tag")), why);
        // A dry run tells it too, with the secret or without, but for the
        // profile: it may sign what a main push packed.
        for dry in [&on("branch")[..], &[("GITHUB_REF_TYPE", "branch")]] {
            let out = run(&dir, dry);
            if field == "profile" {
                assert!(out.status.success(), "{}", text(&out));
            } else {
                refused(&dir, &out, why);
            }
        }
        // Without its manifest nobody knows what it is.
        let (fresh, _) = release_dir("unnamed");
        std::fs::remove_file(fresh.join(file)).unwrap();
        refused(&fresh, &run(&fresh, &on("tag")), file);
    }
    let (dir, archives) = release_dir("changed");
    std::fs::write(dir.join(INSTALLER), "another").unwrap();
    refused(&dir, &run(&dir, &on("tag")), "is not the file");
    std::fs::write(dir.join(INSTALLER), "installer").unwrap();
    std::fs::write(dir.join("extra.zip"), "archive").unwrap();
    refused(&dir, &run(&dir, &on("tag")), "extra.zip is no package");
    std::fs::remove_file(dir.join("extra.zip")).unwrap();
    // Another version or commit than the packages', another tag than the
    // version's, and half a commit.
    let other = run_for(&dir, "0.1.0-beta.4", COMMIT, &on("branch"));
    refused(&dir, &other, "is no package of version");
    let other = run_for(&dir, VERSION, &"f".repeat(40), &on("tag"));
    refused(&dir, &other, "names the commit");
    let short = run_for(&dir, VERSION, &COMMIT[..10], &on("branch"));
    refused(&dir, &short, "is no full commit");
    let mut tag = on("tag").to_vec();
    tag.push(("GITHUB_REF_NAME", "v0.1.0-beta.4"));
    refused(&dir, &run(&dir, &tag), "is not version");
    // As it was, it is signed.
    let out = run(&dir, &on("tag"));
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(sigs(&dir).len(), archives.len());
}

/// `workflow_dispatch` is the dry run: without the secret it says so and
/// goes on, so a fork can still build.
#[test]
fn a_dry_run_without_the_secret_signs_nothing_and_goes_on() {
    let (dir, _) = release_dir("dry");
    let out = run(&dir, &[("GITHUB_REF_TYPE", "branch")]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("::warning::"));
    assert!(sigs(&dir).is_empty());
}

/// A secret that is not the key the client is compiled with signs, and
/// then fails the release: the players' updaters would refuse every
/// archive.
#[test]
fn a_secret_the_client_does_not_trust_fails_the_release() {
    let (dir, _) = release_dir("untrusted");
    let out = run(
        &dir,
        &[
            ("GITHUB_REF_TYPE", "tag"),
            ("BAYLEE_UPDATE_SIGNING_KEY", &seed_text()),
        ],
    );
    assert!(!out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("no trusted key"), "{}", text(&out));
}

#[test]
fn a_malformed_secret_fails_the_release() {
    let (dir, _) = release_dir("malformed");
    let out = run(
        &dir,
        &[
            ("GITHUB_REF_TYPE", "tag"),
            ("BAYLEE_UPDATE_SIGNING_KEY", "not a key"),
        ],
    );
    assert!(!out.status.success(), "{}", text(&out));
    assert!(sigs(&dir).is_empty());
}

#[test]
fn no_archive_at_all_fails() {
    let dir = scratch("empty");
    let out = run(
        &dir,
        &[
            ("GITHUB_REF_TYPE", "tag"),
            ("BAYLEE_UPDATE_SIGNING_KEY", &seed_text()),
        ],
    );
    assert!(!out.status.success(), "{}", text(&out));
}

/// The workflow runs `release` on the tag with the secret, and publishes
/// only after it, refusing an archive without its signature.
#[test]
fn the_release_workflow_signs_before_it_publishes() {
    let workflow = std::fs::read_to_string(root().join(".github/workflows/release.yml")).unwrap();
    // A job is its `  name:` line and every line up to the next one
    // indented the same.
    let lines: Vec<&str> = workflow.lines().collect();
    let job = |name: &str| -> String {
        let head = format!("  {name}:");
        let start = lines
            .iter()
            .position(|l| *l == head)
            .unwrap_or_else(|| panic!("no job {name}"));
        let end = lines[start + 1..]
            .iter()
            .position(|l| l.starts_with("  ") && !l.starts_with("   "))
            .map_or(lines.len(), |i| start + 1 + i);
        lines[start..end].join("\n")
    };
    // A step is its `      - ` line and everything up to the next one.
    let step_with = |job: &str, needle: &str| -> String {
        let steps: Vec<&str> = job.split("\n      - ").collect();
        let found: Vec<&&str> = steps.iter().filter(|s| s.contains(needle)).collect();
        assert_eq!(found.len(), 1, "one step holds {needle}: {job}");
        (*found[0]).to_owned()
    };
    // The signer is built in a job with no secret and no environment, and
    // the job that holds the seed checks nothing out and compiles nothing:
    // a step of its own would be no wall against a build script.
    let signer = job("signer");
    assert!(
        signer.contains("cargo build --locked -q -p baylee-update --bin baylee-update-sign"),
        "{signer}"
    );
    assert!(!signer.contains("secrets."), "{signer}");
    assert!(!signer.contains("environment:"), "{signer}");
    let sign = job("sign");
    assert!(sign.contains("environment: release"), "{sign}");
    let signing = step_with(
        &sign,
        "BAYLEE_UPDATE_SIGNING_KEY: ${{ secrets.BAYLEE_UPDATE_SIGNING_KEY }}",
    );
    assert!(
        signing.contains("signer/baylee-update-sign release out"),
        "{signing}"
    );
    for compiles in ["cargo ", "rust-toolchain", "rust-cache", "actions/checkout"] {
        assert!(!sign.contains(compiles), "{compiles} in sign: {sign}");
    }
    assert!(!workflow.contains("BAYLEE_UPDATE_VERIFY_KEY"));
    // Likewise the write token: the notes compile in a job that reads only,
    // and `publish` uploads what it is handed.
    let notes = job("notes");
    assert!(
        notes.contains("cargo tools release installer-sums"),
        "{notes}"
    );
    assert!(notes.contains(".sig"), "{notes}");
    assert!(!notes.contains("contents: write"), "{notes}");
    assert!(!notes.contains("GH_TOKEN"), "{notes}");
    // The client's profile: its checksum and the section on rebuilding come
    // from the rows' records, and the list `publish` uploads from the notes
    // job, which also runs in a dry run and shows both there.
    assert!(
        notes.contains(
            "cargo tools release profile-notes out profile-builds \"$CLIENT_PROFILE\" \"$GITHUB_REF_NAME\""
        ),
        "{notes}"
    );
    assert!(
        notes.contains("cargo tools release assets out > assets.txt"),
        "{notes}"
    );
    assert!(notes.contains("out/*.profdata.sha256"), "{notes}");
    assert!(notes.contains("$GITHUB_STEP_SUMMARY"), "{notes}");
    assert!(!notes.contains("if: github.ref_type == 'tag'"), "{notes}");
    let publish = job("publish");
    assert!(
        publish.contains("needs: [version, build, sign, notes, central]"),
        "{publish}"
    );
    // Tags only, and not the implicit success(): a skipped job above `notes`
    // must not skip the publication (v0.4.2).
    assert!(
        publish.contains("if: ${{ !cancelled() && !failure() && needs.central.result == 'success' && github.ref_type == 'tag' }}"),
        "{publish}"
    );
    assert!(
        publish.contains("mapfile -t assets < assets.txt")
            && publish.contains("gh release create \"$GITHUB_REF_NAME\" \"${assets[@]}\""),
        "{publish}"
    );
    // The list comes from a job that compiles: before gh sees it, every line
    // must be a plain file name in out/, no flag and no path from elsewhere.
    let guard = "[[ $asset =~ ^out/[A-Za-z0-9][A-Za-z0-9._+-]*$ ]] || { echo \"::error::not a file in out/: $asset\"; exit 1; }";
    let guarded = publish.find(guard).expect("publish checks each asset line");
    assert!(
        guarded < publish.find("gh release create").unwrap(),
        "{publish}"
    );
    for compiles in ["cargo ", "rust-toolchain", "rust-cache", "actions/checkout"] {
        assert!(
            !publish.contains(compiles),
            "{compiles} in publish: {publish}"
        );
    }
    // Only the release build may replace itself (the client's
    // `update::native::is_release_build`): the build step says so, and it
    // builds the three binaries the package ships (client, launcher and the
    // LLM seat bridge, since beta.7), with the whole workspace as
    // the selection so their dependencies' features are the workspace's.
    let build =
        std::fs::read_to_string(root().join(".github/workflows/client-packages.yml")).unwrap();
    let config = std::fs::read_to_string(root().join(".cargo/config.toml")).unwrap();
    assert!(
        build.contains("BAYLEE_RELEASE_BUILD: '1'")
            && build.contains("cargo build-client --profile \"$PACKAGE_PROFILE\"")
            // A release, with or without the client's profile, builds `dist`.
            && build.contains("PACKAGE_PROFILE: ${{ (inputs.release || inputs.client-profile != '') && 'dist' || 'package-check' }}")
            && config.contains(
                "build-client = \"build --locked --workspace --bin baylee-client --bin baylee-launch --bin baylee-party --bin baylee-seat --bin baylee-engine-local\""
            ),
        "{build}"
    );
}
