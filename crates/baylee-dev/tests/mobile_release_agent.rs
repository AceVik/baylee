//! The Android agent as launchd runs it, against a repository, a GitHub, an
//! SDK and a build made of shell scripts in a temporary home. The signed
//! package is there from the start, so no run here opens the Keychain.
#![cfg(all(target_os = "macos", feature = "android-agent"))]
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
    process::Command,
};

const TAG: &str = "v0.4.5-beta.o1";
const APK: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

struct Mac {
    dir: tempfile::TempDir,
    sha: String,
    pin: String,
    /// What the shell exports beside its toolchains and a token: the
    /// addresses of a release client, unless a test changes it.
    exports: Vec<(&'static str, String)>,
}

fn addresses() -> Vec<(&'static str, String)> {
    vec![
        (
            "BAYLEE_FEEDBACK_PUBLIC_URL",
            "https://feedback.example.org".into(),
        ),
        (
            "BAYLEE_REPORT_PUBLIC_URL",
            "https://gateway.example.org".into(),
        ),
    ]
}

impl Mac {
    /// The release is tagged with a signature if `signed`, and its APK (the
    /// bytes `abc`) signed with the certificate `apksigner` is made to name.
    fn new(signed: bool) -> Self {
        let mut mac = Self {
            dir: tempfile::tempdir().unwrap(),
            sha: String::new(),
            pin: "ab".repeat(32),
            exports: addresses(),
        };
        let repo = mac.at("repo");
        fs::create_dir(&repo).unwrap();
        ran(Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-f"])
            .arg(mac.at("key")));
        let key = fs::read_to_string(mac.at("key.pub")).unwrap();
        fs::write(mac.at("signers"), format!("owner@example.org {key}")).unwrap();
        fs::write(repo.join("file"), "").unwrap();
        mac.git(&["init", "--quiet", "--initial-branch=main"]);
        mac.git(&["add", "file"]);
        mac.git(&["commit", "--quiet", "-m", "chore(release): 0.4.5-beta.o1"]);
        // Settings of the user's that would send the fetch elsewhere.
        fs::create_dir(mac.at("home")).unwrap();
        let settings = format!("[url \"/nowhere\"]\n\tinsteadOf = {}\n", repo.display());
        fs::write(mac.at("home/.gitconfig"), settings).unwrap();
        let key = mac.at("key").display().to_string();
        let how = if signed { ["-u", &key] } else { ["-a", "-f"] };
        mac.git(&["tag", how[0], how[1], "-m", "x", TAG]);
        mac.sha = mac.git(&["rev-parse", "HEAD"]);
        mac.scripts();

        let package = mac.agent().join(&mac.sha).join("android");
        fs::create_dir_all(&package).unwrap();
        fs::set_permissions(mac.agent(), fs::Permissions::from_mode(0o700)).unwrap();
        let name = format!("mobile-android-{}", mac.sha);
        fs::write(package.join(format!("{name}.apk")), "abc").unwrap();
        let record = json!({"commit": mac.sha, "version": &TAG[1..], "sha256": APK,
            "certificate_sha256": mac.pin});
        fs::write(package.join(format!("{name}.json")), record.to_string()).unwrap();
        fs::write(mac.at("certificate"), &mac.pin).unwrap();
        let release = json!([{"tag_name": TAG, "draft": false, "assets": []}]);
        fs::write(mac.at("releases"), release.to_string()).unwrap();
        fs::write(mac.at("branches"), "[]").unwrap();
        let draft = json!({"isDraft": true, "assets": []});
        fs::write(mac.at("draft"), draft.to_string()).unwrap();
        mac
    }

    fn scripts(&self) {
        let root = self.dir.path().display();
        let git = Command::new("which").arg("git").output().unwrap();
        let git = String::from_utf8(git.stdout).unwrap();
        let git = git.trim();
        let sha = &self.sha;
        let object = self.git(&["rev-parse", TAG]);
        let handed = json!({"isDraft": true, "assets": [
            {"name": format!("mobile-android-{sha}.apk"), "digest": format!("sha256:{APK}")},
            {"name": format!("mobile-android-{sha}.json"), "digest": "sha256:00"}]});
        fs::write(self.at("handed"), handed.to_string()).unwrap();
        for (path, script) in [
            (
                "bin/git",
                format!(
                    "[ -z \"$GH_TOKEN\" ] && [ \"$GIT_CONFIG_GLOBAL\" = /dev/null ] || exit 7\n\
                     for a do shift; [ \"$a\" = https://github.com/AceVik/baylee.git ] && a='{root}/repo'; \
                     set -- \"$@\" \"$a\"; done; exec {git} \"$@\""
                ),
            ),
            (
                "bin/gh",
                format!(
                    "case \"$*\" in\n\
                     *releases?per_page*) cat '{root}/releases';;\n\
                     *git/ref/tags/{TAG}) echo '{{\"object\":{{\"sha\":\"{object}\"}}}}';;\n\
                     *matching-refs/heads/{TAG}) cat '{root}/branches';;\n\
                     'release view'*) cat '{root}/draft';;\n\
                     'release download'*) cat '{root}/home/.local/share/baylee/mobile-release/agent/{sha}/android/mobile-android-{sha}.json';;\n\
                     'workflow run'*) echo \"$*\" >> '{root}/calls'; [ ! -e '{root}/offline' ];;\n\
                     *) echo \"$*\" >&2; exit 9;; esac"
                ),
            ),
            (
                "bin/cargo",
                format!(
                    "[ -n \"$BAYLEE_REPORT_PUBLIC_URL\" ] && [ -z \"$GH_TOKEN\" ] || exit 7\n\
                     echo \"cargo $1\" >> '{root}/calls'; mkdir -p target/tools\n\
                     cp '{root}/upload' target/tools/baylee-tools"
                ),
            ),
            (
                "upload",
                format!("echo upload >> '{root}/calls'; cp '{root}/handed' '{root}/draft'"),
            ),
            ("bin/osascript", format!("echo notified >> '{root}/calls'")),
            (
                "jdk/bin/java",
                format!(
                    "[ -z \"$GH_TOKEN\" ] || exit 7\n\
                     echo 'Verified using v2 scheme (APK Signature Scheme v2): true'\n\
                     echo 'Number of signers: 1'\n\
                     echo 'Signer #1 certificate DN: CN=Baylee'\n\
                     echo \"Signer #1 certificate SHA-256 digest: $(cat '{root}/certificate')\""
                ),
            ),
            ("jdk/bin/keytool", "exit 1".into()),
            ("sdk/build-tools/35.0.0/lib/apksigner.jar", String::new()),
            ("sdk/platforms/android-35/android.jar", String::new()),
        ] {
            let path = self.at(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn agent(&self) -> PathBuf {
        self.at("home/.local/share/baylee/mobile-release/agent")
    }

    fn git(&self, args: &[&str]) -> String {
        ran(Command::new("git")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .current_dir(self.at("repo"))
            .args(["-c", "user.name=Test", "-c", "user.email=t@example.org"])
            .args(["-c", "gpg.format=ssh"])
            .args(args))
    }

    /// The exit code and the log of `android-follow` with `args`.
    fn follow(&self, args: &[&str]) -> (Option<i32>, String) {
        let path = format!("{}:/usr/bin:/bin", self.at("bin").display());
        let out = Command::new(env!("CARGO_BIN_EXE_baylee-dev"))
            .env_clear()
            .envs(self.exports.iter().map(|(key, value)| (key, value)))
            .env("PATH", path)
            .env("HOME", self.at("home"))
            .env("ANDROID_HOME", self.at("sdk"))
            .env("JAVA_HOME", self.at("jdk"))
            .env("GH_TOKEN", "secret")
            .current_dir(self.at("repo"))
            .arg("android-follow")
            .args(args)
            .output()
            .unwrap();
        let log = [out.stdout, out.stderr].concat();
        (out.status.code(), String::from_utf8(log).unwrap())
    }

    fn tick(&self) -> (Option<i32>, String) {
        let signers = self.at("signers").display().to_string();
        let args = ["--after", "0.4.4-beta.o1", "--certificate", &self.pin];
        self.follow(&[&args[..], &["--avd", "Release", "--signers", &signers]].concat())
    }

    fn state(&self) -> Value {
        let json = fs::read(self.agent().join(format!("{TAG}.json"))).unwrap();
        serde_json::from_slice(&json).unwrap()
    }

    fn calls(&self) -> String {
        fs::read_to_string(self.at("calls")).unwrap_or_default()
    }

    /// No clone or half-written file is left, whatever happened.
    fn is_tidy(&self) {
        for entry in fs::read_dir(self.agent()).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            assert!(!name.starts_with('.'), "{name} is left");
        }
    }
}

fn ran(command: &mut Command) -> String {
    let out = command.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

fn contains(path: &Path, text: &str) -> bool {
    fs::read_to_string(path).unwrap().contains(text)
}

#[test]
fn mobile_release_agent_stops_at_an_unsigned_tag_and_says_so_once() {
    let mac = Mac::new(false);
    let (code, log) = mac.tick();
    assert_eq!(code, Some(1), "{log}");
    assert!(log.contains("no signature by a key in"), "{log}");
    assert_eq!(mac.state()["next_try"], Value::Null);
    let (code, log) = mac.tick();
    assert_eq!(code, Some(0), "{log}");
    assert!(log.contains("stopped until --retry"), "{log}");
    assert_eq!(mac.calls(), "notified\n");
    mac.is_tidy();

    let (code, log) = mac.follow(&["--retry", &TAG[1..]]);
    assert_eq!(code, Some(0), "{log}");
    assert_eq!(mac.tick().0, Some(1), "tried again");
}

#[test]
fn mobile_release_agent_does_not_build_again_after_a_failed_dispatch() {
    let mac = Mac::new(true);
    fs::write(mac.at("offline"), "").unwrap();
    // What a killed run and a finished build leave, and a log grown too long.
    fs::create_dir(mac.agent().join(".tag-killed")).unwrap();
    let unsigned = mac.agent().join(&mac.sha).join("android-unsigned");
    fs::create_dir(&unsigned).unwrap();
    let grown = mac.at("home/Library/Logs/app.baylee.android-release.log");
    fs::create_dir_all(grown.parent().unwrap()).unwrap();
    fs::write(&grown, "a line\n".repeat(1_300_000)).unwrap();
    let (code, log) = mac.tick();
    assert_eq!(code, Some(1), "{log}");
    assert!(grown.metadata().unwrap().len() < 3_000_000);
    assert!(unsigned.exists(), "not handed over yet");
    let dispatch = format!(
        "workflow run android.yml --repo AceVik/baylee --ref {TAG} -f certificate={}\n",
        mac.pin
    );
    assert_eq!(mac.calls(), format!("cargo build\nupload\n{dispatch}"));
    assert_eq!(mac.state()["stage"], "dispatch");
    mac.is_tidy();

    let (code, log) = mac.tick();
    assert_eq!(code, Some(0), "{log}");
    assert!(log.contains("next try 20"), "{log}");

    // The quarter of an hour is over and GitHub is back.
    let mut state = mac.state();
    state["next_try"] = 1.into();
    let file = mac.agent().join(format!("{TAG}.json"));
    fs::write(&file, state.to_string()).unwrap();
    fs::remove_file(mac.at("offline")).unwrap();
    fs::remove_file(mac.at("calls")).unwrap();
    let (code, log) = mac.tick();
    assert_eq!(code, Some(0), "{log}");
    assert_eq!(mac.calls(), dispatch, "nothing but the dispatch");
    assert!(contains(&file, "\"done\""));
    assert!(!unsigned.exists());
    assert!(mac.tick().1.contains("handed over"));
    assert_eq!(mac.calls(), dispatch, "and that once");
}

#[test]
fn mobile_release_agent_asks_the_apk_for_its_certificate() {
    let mac = Mac::new(true);
    fs::write(mac.at("certificate"), "cd".repeat(32)).unwrap();
    let (code, log) = mac.tick();
    assert_eq!(code, Some(1), "{log}");
    assert!(log.contains("the APK is signed with cdcd"), "{log}");
    assert_eq!(mac.calls(), "cargo build\nnotified\n");
    assert_eq!(mac.state()["next_try"], Value::Null);
}

#[test]
fn mobile_release_agent_starts_no_workflow_beside_a_branch_of_that_name() {
    let mac = Mac::new(true);
    let branch = json!([{"ref": format!("refs/heads/{TAG}")}]);
    fs::write(mac.at("branches"), branch.to_string()).unwrap();
    let (code, log) = mac.tick();
    assert_eq!(code, Some(1), "{log}");
    assert!(log.contains("there is a branch named"), "{log}");
    assert_eq!(mac.calls(), "cargo build\nupload\nnotified\n");
}

#[test]
fn mobile_release_agent_needs_its_setup_unless_it_only_checks() {
    let mut mac = Mac::new(true);
    let args = ["--after", "0.4.4-beta.o1", "--certificate", &mac.pin];
    let args = [&args[..], &["--avd", "Release"]].concat();
    for more in [None, Some("--launch-agent")] {
        let (code, log) = mac.follow(&[&args[..], more.as_slice()].concat());
        assert_eq!(code, Some(2), "{log}");
        assert!(log.contains("--signers"), "{log}");
    }
    assert_eq!(mac.follow(&[]).0, Some(2));
    mac.exports.clear();
    let (code, log) = mac.follow(&[&args[..], &["--check"]].concat());
    assert_eq!(code, Some(1), "{log}");
    for line in [
        "ok      release: v0.4.5-beta.o1, not tried yet",
        "FAILED  tag signers: name the file",
        "FAILED  client addresses: set BAYLEE_FEEDBACK_PUBLIC_URL",
        "FAILED  keystore: there is no Android release keystore",
    ] {
        assert!(log.contains(line), "{log}");
    }
    assert!(!mac.agent().join(format!("{TAG}.json")).exists());

    let signers = mac.at("signers").display().to_string();
    let more = ["--signers", &signers, "--launch-agent"];
    let (code, log) = mac.follow(&[&args[..], &more].concat());
    assert_eq!(code, Some(1), "{log}");
    assert!(log.contains("set BAYLEE_FEEDBACK_PUBLIC_URL"), "{log}");
    mac.exports = addresses();
    // What a run needs to find the key and the sign-in it was checked with.
    let elsewhere = [
        "BAYLEE_ANDROID_KEYSTORE",
        "BAYLEE_ANDROID_ALIAS",
        "GH_CONFIG_DIR",
    ]
    .map(|key| (key, mac.at(key).display().to_string()));
    mac.exports.extend(elsewhere.clone());
    let (code, job) = mac.follow(&[&args[..], &more].concat());
    assert_eq!(code, Some(0), "{job}");
    let job: Value = serde_json::from_str(&job).unwrap();
    assert_eq!(job["ProgramArguments"][9], signers.as_str());
    let settings = &job["EnvironmentVariables"];
    for (key, value) in addresses().into_iter().chain(elsewhere) {
        assert_eq!(settings[key], value, "{key}");
    }
    assert!(settings.get("GH_TOKEN").is_none());
}

#[test]
fn mobile_release_agent_builds_nothing_the_draft_would_refuse() {
    let mac = Mac::new(true);
    let other = json!({"isDraft": true, "assets": [
        {"name": format!("mobile-android-{}.apk", mac.sha), "digest": "sha256:00"}]});
    fs::write(mac.at("draft"), other.to_string()).unwrap();
    let (code, log) = mac.tick();
    assert_eq!(code, Some(1), "{log}");
    assert!(log.contains("another or a broken package"), "{log}");
    assert_eq!(mac.calls(), "notified\n");
}

#[test]
fn mobile_release_agent_uploads_no_apk_that_differs_from_its_record() {
    let mac = Mac::new(true);
    let package = mac.agent().join(&mac.sha).join("android");
    let apk = package.join(format!("mobile-android-{}.apk", mac.sha));
    fs::write(apk, "abd").unwrap();
    let (code, log) = mac.tick();
    assert_eq!(code, Some(1), "{log}");
    assert!(log.contains("not what its record says"), "{log}");
    assert_eq!(mac.calls(), "cargo build\nnotified\n");
}

#[test]
fn mobile_release_agent_sends_nothing_to_a_public_release() {
    let mac = Mac::new(true);
    let public = json!({"isDraft": false, "assets": []});
    fs::write(mac.at("draft"), public.to_string()).unwrap();
    let (code, log) = mac.tick();
    assert_eq!(code, Some(1), "{log}");
    assert!(log.contains("client-profiles is not a draft"), "{log}");
    assert_eq!(mac.calls(), "");
}

#[test]
fn mobile_release_agent_runs_with_no_signers_file_others_can_write() {
    let mac = Mac::new(true);
    fs::set_permissions(mac.at("signers"), fs::Permissions::from_mode(0o666)).unwrap();
    let (code, log) = mac.tick();
    assert_eq!(code, Some(1), "{log}");
    assert!(log.contains("others can write"), "{log}");
    assert_eq!(mac.calls(), "");
}

#[test]
fn mobile_release_agent_runs_only_once_at_a_time() {
    let mac = Mac::new(true);
    let other = fs::File::create(mac.agent().join("worker.lock")).unwrap();
    other.lock().unwrap();
    let (code, log) = mac.tick();
    assert_eq!(code, Some(1), "{log}");
    assert!(log.contains("already running"), "{log}");
    assert_eq!(mac.calls(), "");
    drop(other);
    assert_eq!(mac.tick().0, Some(0));
}

/// The `gpg` here knows the tag's key unless it is given another home than
/// the user's.
#[test]
fn mobile_release_agent_takes_no_signature_of_the_users_gpg_keys() {
    let mac = Mac::new(false);
    let text = mac.git(&["cat-file", "tag", TAG]);
    let signature = "-----BEGIN PGP SIGNATURE-----\n\nabc\n-----END PGP SIGNATURE-----\n";
    let file = mac.at("tag");
    fs::write(&file, format!("{text}\n{signature}")).unwrap();
    let object = mac.git(&["hash-object", "-t", "tag", "-w", file.to_str().unwrap()]);
    mac.git(&["update-ref", &format!("refs/tags/{TAG}"), &object]);
    mac.scripts();
    let root = mac.dir.path().display();
    let gpg = format!(
        "#!/bin/sh\necho asked >> '{root}/gpg'\n\
         case \"$GNUPGHOME\" in ''|'{root}'/*) ;; *) exit 2;; esac\n\
         printf '[GNUPG:] NEWSIG\\n[GNUPG:] GOODSIG 0123456789ABCDEF Owner\\n'\n"
    );
    fs::write(mac.at("bin/gpg"), gpg).unwrap();
    fs::set_permissions(mac.at("bin/gpg"), fs::Permissions::from_mode(0o700)).unwrap();
    // With the user's keys, git takes the tag.
    let program = format!("gpg.program={}", mac.at("bin/gpg").display());
    ran(Command::new("git")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("GNUPGHOME")
        .current_dir(mac.at("repo"))
        .args(["-c", &program, "verify-tag", TAG]));
    fs::remove_file(mac.at("gpg")).unwrap();
    let (code, log) = mac.tick();
    assert_eq!(code, Some(1), "{log}");
    assert!(log.contains("no signature by a key in"), "{log}");
    assert!(contains(&mac.at("gpg"), "asked"));
}
