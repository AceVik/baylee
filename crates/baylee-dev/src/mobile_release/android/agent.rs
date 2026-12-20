//! Opt-in release Mac task. launchd runs the installed binary periodically.
//! Only a published, annotated release on main can reach the signer.
use super::{Options, Platform, commit, output, sign_local};
use anyhow::{Context, Result, ensure};
use baylee_update::Version;
use serde_json::Value;
use std::{
    env,
    ffi::OsString,
    fs,
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

const REPO: &str = "AceVik/baylee";
const SERIAL: &str = "emulator-5580";

#[derive(clap::Args)]
pub struct Follow {
    /// The release already handled by hand. Only newer versions qualify.
    #[arg(long)]
    after: Version,
    /// Expected APK signer SHA-256, 64 lowercase hex characters.
    #[arg(long)]
    certificate: String,
    /// Dedicated ARM64 AVD name, run headless and read-only.
    #[arg(long)]
    avd: String,
    /// Only list the candidate. Never build, open the Keychain or publish.
    #[arg(long)]
    check: bool,
    /// Print a per-user launchd property list as JSON. No job is installed.
    #[arg(long, conflicts_with = "check")]
    launch_agent: bool,
}

pub(super) fn password() -> Result<OsString> {
    let entry = baylee_keyring::Entry::new("app.baylee.android.release", "baylee-release")
        .map_err(|_| anyhow::anyhow!("could not open login Keychain"))?;
    let pass = entry.get_password().map_err(|_| {
        anyhow::anyhow!(
            "allow the installed release agent to read the Android password in Keychain"
        )
    })?;
    ensure!(!pass.is_empty(), "empty Android password");
    Ok(pass.into())
}

fn capture(command: &mut Command) -> Result<String> {
    let out = command.stderr(Stdio::inherit()).output()?;
    ensure!(
        out.status.success(),
        "failed: {}",
        command.get_program().to_string_lossy()
    );
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

fn run(command: &mut Command) -> Result<()> {
    ensure!(
        command.status()?.success(),
        "failed: {}",
        command.get_program().to_string_lossy()
    );
    Ok(())
}

fn git(args: &[&str]) -> Result<String> {
    capture(Command::new("git").args(args))
}

fn candidate(releases: &[Value], after: &Version) -> Option<Version> {
    let (version, row) = releases
        .iter()
        .filter(|r| r["draft"] == false)
        .filter_map(|r| {
            let name = r["tag_name"].as_str()?.strip_prefix('v')?;
            let v = Version::parse(name).ok()?;
            (v.build.is_empty()
                && baylee_update::version::build_number(&v)?
                    > baylee_update::version::build_number(after)?)
            .then_some((v, r))
        })
        .max_by_key(|(v, _)| baylee_update::version::build_number(v))?;
    let apk = format!("Baylee-{version}-android-arm64-test.apk");
    let assets = row["assets"].as_array()?;
    (!assets.iter().any(|a| a["name"] == apk)).then_some(version)
}

fn latest(after: &Version) -> Result<Option<Version>> {
    let json =
        capture(Command::new("gh").args(["api", "repos/AceVik/baylee/releases?per_page=30"]))?;
    Ok(candidate(
        &serde_json::from_str::<Vec<Value>>(&json)?,
        after,
    ))
}

struct Emulator(Child);
impl Drop for Emulator {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn boot(avd: &str) -> Result<Emulator> {
    let sdk = crate::mobile::android_env_for("26")?
        .into_iter()
        .find(|(k, _)| k == "ANDROID_HOME")
        .context("Android SDK")?
        .1;
    let adb = Path::new(&sdk).join("platform-tools/adb");
    ensure!(
        !capture(Command::new(&adb).arg("devices"))?.contains(SERIAL),
        "release emulator port is in use"
    );
    let mut device = Emulator(
        Command::new(Path::new(&sdk).join("emulator/emulator"))
            .args([
                "-avd",
                avd,
                "-port",
                "5580",
                "-no-window",
                "-no-audio",
                "-no-snapshot",
                "-read-only",
            ])
            .spawn()?,
    );
    let start = Instant::now();
    loop {
        ensure!(
            device.0.try_wait()?.is_none() && start.elapsed() < Duration::from_secs(240),
            "release emulator failed to boot"
        );
        let out = Command::new(&adb)
            .args(["-s", SERIAL, "shell", "getprop", "sys.boot_completed"])
            .output()?;
        if out.status.success() && out.stdout.trim_ascii() == b"1" {
            return Ok(device);
        }
        std::thread::sleep(Duration::from_secs(3));
    }
}

fn verify_tag(tag: &str, version: &Version) -> Result<String> {
    let sha = git(&["rev-parse", &format!("refs/tags/{tag}^{{commit}}")])?;
    ensure!(
        git(&["cat-file", "-t", &format!("refs/tags/{tag}")])? == "tag",
        "expected an annotated release tag"
    );
    git(&[
        "merge-base",
        "--is-ancestor",
        &sha,
        "refs/remotes/origin/main",
    ])?;
    let subject = git(&["show", "-s", "--format=%s", &sha])?;
    ensure!(
        subject
            .split_once(", ")
            .map_or(subject.as_str(), |(prefix, _)| prefix)
            == format!("chore(release): {version}"),
        "unexpected release subject"
    );
    let remote = capture(Command::new("gh").args([
        "api",
        &format!("repos/{REPO}/commits/{tag}"),
        "--jq",
        ".sha",
    ]))?;
    ensure!(remote == sha && commit()? == sha, "tag or checkout moved");
    Ok(sha)
}

impl Follow {
    pub fn run(self) -> Result<i32> {
        ensure!(
            self.certificate.len() == 64
                && self
                    .certificate
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
            "invalid SHA-256 pin"
        );
        ensure!(
            baylee_update::version::build_number(&self.after).is_some(),
            "invalid baseline release"
        );
        if self.launch_agent {
            let home = env::home_dir().context("missing home")?;
            let label = "app.baylee.android-release";
            let plist = serde_json::json!({
                "Label": label,
                "WorkingDirectory": env::current_dir()?,
                "ProgramArguments": [env::current_exe()?, "android-follow", "--after",
                    self.after.to_string(), "--certificate", self.certificate, "--avd", self.avd],
                "EnvironmentVariables": {
                    "PATH": format!("{}/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin", home.display())
                },
                "StartInterval": 900,
                "RunAtLoad": true,
                "StandardErrorPath": home.join("Library/Logs/app.baylee.android-release.log"),
                "StandardOutPath": home.join("Library/Logs/app.baylee.android-release.log")
            });
            println!("{}", serde_json::to_string_pretty(&plist)?);
            return Ok(0);
        }
        let Some(version) = latest(&self.after)? else {
            eprintln!("No newer release needs an APK.");
            return Ok(0);
        };
        let tag = format!("v{version}");
        eprintln!("Release candidate {tag}");
        if self.check {
            return Ok(0);
        }
        for var in [
            "BAYLEE_ANDROID_STORE_PASSWORD",
            "BAYLEE_ANDROID_KEY_PASSWORD",
            "CARGO_TARGET_DIR",
            "BAYLEE_ANDROID_KEYSTORE",
            "BAYLEE_ANDROID_ALIAS",
        ] {
            ensure!(
                env::var_os(var).is_none(),
                "unset {var} for the release agent"
            );
        }
        let root = env::current_dir()?;
        let dir = output::private_directory(&output::default_directory()?.join("agent"), &root)?;
        let lock = fs::File::create(dir.join("worker.lock"))?;
        lock.try_lock().context("Android worker already running")?;
        let done = dir.join(format!("{tag}.requested"));
        if done.try_exists()? {
            return Ok(0);
        }
        let tree = tempfile::tempdir_in(&dir)?;
        // Local objects save a full download. Fetch the exact tag and main
        // from the canonical repository; never rely on the current branch.
        run(Command::new("git")
            .args([
                "clone",
                "--quiet",
                "--no-checkout",
                "--no-tags",
                "--local",
                ".",
            ])
            .arg(tree.path()))?;
        env::set_current_dir(tree.path())?;
        let result = self.process(&version, &tag, &dir, &done);
        env::set_current_dir(root)?;
        result
    }

    fn process(&self, version: &Version, tag: &str, dir: &Path, done: &Path) -> Result<i32> {
        git(&[
            "remote",
            "set-url",
            "origin",
            "https://github.com/AceVik/baylee.git",
        ])?;
        git(&[
            "fetch",
            "--no-tags",
            "origin",
            "+refs/heads/main:refs/remotes/origin/main",
            &format!("+refs/tags/{tag}:refs/tags/{tag}"),
        ])?;
        git(&[
            "checkout",
            "--quiet",
            "--detach",
            &format!("refs/tags/{tag}"),
        ])?;
        let sha = verify_tag(tag, version)?;
        run(Command::new("cargo").args([
            "build",
            "--locked",
            "--profile",
            "tools",
            "-p",
            "baylee-dev",
            "-p",
            "baylee-tools",
            "--bin",
            "baylee-dev",
            "--bin",
            "baylee-tools",
        ]))?;
        let tools = "target/tools/baylee-tools";
        run(Command::new(tools).args(["release", "preflight"]))?;
        let place = dir.join(&sha);
        let prepared = place.join(super::PREPARED);
        if !prepared.exists() {
            let _device = boot(&self.avd)?;
            run(Command::new("target/tools/baylee-dev")
                .args(["mobile-release", "android", "--device", SERIAL, "--output"])
                .arg(dir))?;
        }
        let name = output::record_name("android", &sha);
        let record: Value = serde_json::from_slice(&fs::read(prepared.join(&name))?)?;
        ensure!(
            record["version"] == version.to_string() && record["commit"] == sha,
            "unexpected build record"
        );
        ensure!(
            latest(&self.after)?.as_ref() == Some(version) && verify_tag(tag, version)? == sha,
            "release changed during build"
        );
        let options = Options {
            platform: Platform::Android,
            device: None,
            output: Some(dir.to_owned()),
            check: false,
            sign: true,
            trial: false,
        };
        sign_local(&options, dir, Some(&self.certificate))?;
        let signed = place.join("android");
        let record: Value = serde_json::from_slice(&fs::read(signed.join(name))?)?;
        let apk = signed.join(format!("mobile-android-{sha}.apk"));
        ensure!(
            record["certificate_sha256"] == self.certificate
                && record["commit"] == sha
                && record["sha256"] == output::digest(&apk)?,
            "incorrect signed package"
        );
        run(Command::new(tools)
            .args(["release", "android-upload"])
            .arg(dir))?;
        ensure!(
            verify_tag(tag, version)? == sha,
            "tag moved before dispatch"
        );
        run(Command::new("gh").args([
            "workflow",
            "run",
            "android.yml",
            "--repo",
            REPO,
            "--ref",
            tag,
            "-f",
            &format!("certificate={}", self.certificate),
        ]))?;
        fs::write(done, sha)?;
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_a_new_published_release_needing_an_apk() {
        let after = Version::parse("0.4.4-beta.o1").unwrap();
        let mut rows = vec![
            json!({"tag_name":"v0.4.4-beta.o1","draft":false,"assets":[]}),
            json!({"tag_name":"v0.4.9-beta.o1","draft":true,"assets":[]}),
            json!({"tag_name":"client-profiles","draft":false,"assets":[]}),
        ];
        assert_eq!(candidate(&rows, &after), None);
        rows.push(json!({"tag_name":"v0.4.5-beta.o1","draft":false,"assets":[]}));
        assert_eq!(
            candidate(&rows, &after).unwrap().to_string(),
            "0.4.5-beta.o1"
        );
        rows.push(json!({"tag_name":"v0.4.6-beta.o1","draft":false,"assets":[{"name":"Baylee-0.4.6-beta.o1-android-arm64-test.apk"}]}));
        assert_eq!(candidate(&rows, &after), None);
    }
}
