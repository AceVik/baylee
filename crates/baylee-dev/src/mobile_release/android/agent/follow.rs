//! The command: one tick of the agent.
use super::{REPO, SERIAL, emulator::boot, git, releases::latest, run, tag::verify_tag};
use crate::mobile_release::{Options, Platform, android, output};
use android::sign_local;
use anyhow::{Context, Result, ensure};
use baylee_update::Version;
use serde_json::Value;
use std::{env, ffi::OsString, fs, path::Path, process::Command};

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

pub(in crate::mobile_release::android) fn password() -> Result<OsString> {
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
        let prepared = place.join(android::PREPARED);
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
