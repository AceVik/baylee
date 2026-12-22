//! The command: one tick of the agent.
use super::{
    check,
    children::{ADDRESSES, KEYSTORE, SIGN_IN, TOOLCHAINS, capture, child, kill_descendants, run},
    disk, emulator, github, launchd, releases,
    state::{Due, Progress, Stage, now, say, utc},
    stop, tag,
    watchdog::{Chosen, lock, watch},
};
use crate::mobile_release::{
    android::{PREPARED, Sdk, sign_local, signing},
    commit_by, output,
};
use anyhow::{Context, Result, ensure};
use baylee_update::Version;
use serde_json::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::exit,
    sync::Mutex,
    time::Duration,
};

/// A build with its training takes 34 minutes on the M1 Max.
const LIMIT: Duration = Duration::from_hours(3);
const LOG_LIMIT: u64 = 8 * 1024 * 1024;

#[derive(clap::Args)]
pub struct Follow {
    /// Forget what happened to this version, so that the next run tries it again.
    #[arg(long, value_name = "VERSION", exclusive = true)]
    retry: Option<Version>,
    #[command(flatten)]
    job: Option<Job>,
}

#[derive(clap::Args)]
pub(super) struct Job {
    /// The release already handled by hand. Only newer versions qualify.
    #[arg(long)]
    pub after: Version,
    /// Expected APK signer SHA-256, 64 lowercase hex characters.
    #[arg(long)]
    pub certificate: String,
    /// Dedicated ARM64 AVD name, run headless and read-only.
    #[arg(long)]
    pub avd: String,
    /// SSH allowed-signers file with the keys that may sign a release tag.
    #[arg(long, required_unless_present = "check")]
    pub signers: Option<PathBuf>,
    /// Name the candidate and check the setup. Never build, sign or publish.
    #[arg(long)]
    check: bool,
    /// With --check: also read the password, and compare the key's certificate with the pin.
    #[arg(long, requires = "check")]
    pub keychain: bool,
    /// Print a per-user launchd property list as JSON. No job is installed.
    #[arg(long, conflicts_with = "check")]
    launch_agent: bool,
}

/// Where the agent keeps everything of its own.
pub(super) fn directory() -> Result<PathBuf> {
    Ok(output::default_directory()?.join("agent"))
}

/// The directory, private and locked until the file is dropped.
fn locked() -> Result<(PathBuf, fs::File)> {
    let dir = output::private_directory(&directory()?, &env::current_dir()?)?;
    let lock = fs::File::create(dir.join("worker.lock"))?;
    lock.try_lock().context("the agent is already running")?;
    Ok((dir, lock))
}

impl Follow {
    /// This git too sees none of the environment.
    pub fn enter_root() -> Result<PathBuf> {
        crate::run::enter_root_by(&mut tag::git(Path::new(".")))
    }

    pub fn run(self) -> Result<i32> {
        if let Some(version) = self.retry {
            let (dir, _lock) = locked()?;
            let file = Progress::file(&dir, &version);
            fs::remove_file(&file).with_context(|| format!("no state in {}", file.display()))?;
            say(&format!("v{version} will be tried again"));
            return Ok(0);
        }
        let job = self.job.context("name the release handled last")?;
        ensure!(
            releases::is_digest(&job.certificate),
            "--certificate is no lowercase SHA-256"
        );
        ensure!(
            baylee_update::version::build_number(&job.after).is_some(),
            "--after is no release version"
        );
        if job.check {
            return Ok(check::report(&job));
        }
        let signers = tag::signers(job.signers.as_deref().context("--signers is missing")?)?;
        check::addresses()?;
        if job.launch_agent {
            println!("{:#}", job.launch_agent(&signers)?);
            return Ok(0);
        }
        job.tick(&signers)
    }
}

impl Job {
    fn launch_agent(&self, signers: &Path) -> Result<Value> {
        let home = env::home_dir().context("no home directory")?;
        let program = env::current_exe()?;
        let after = self.after.to_string();
        let command = [
            program.as_os_str(),
            "android-follow".as_ref(),
            "--after".as_ref(),
            after.as_ref(),
            "--certificate".as_ref(),
            self.certificate.as_ref(),
            "--avd".as_ref(),
            self.avd.as_ref(),
            "--signers".as_ref(),
            signers.as_os_str(),
        ];
        let settings = ADDRESSES
            .into_iter()
            .chain(TOOLCHAINS)
            .chain(KEYSTORE)
            .chain([SIGN_IN])
            .filter_map(|key| Some((key, env::var(key).ok()?)));
        let checkout = env::current_dir()?;
        Ok(launchd::plist(&home, &checkout, &command, settings))
    }

    fn tick(&self, signers: &Path) -> Result<i32> {
        let (dir, _lock) = locked()?;
        let chosen = Chosen::default();
        watch(&chosen, LIMIT, |progress| {
            overdue(progress, std::process::id());
            exit(1)
        });
        let home = env::home_dir().context("no home directory")?;
        disk::cap(&launchd::log(&home), LOG_LIMIT)?;
        disk::sweep(&dir)?;
        let Some(version) = github::latest(&self.after)? else {
            say("no newer release needs an APK");
            return Ok(0);
        };
        let tag = format!("v{version}");
        let mut progress = Progress::load(Progress::file(&dir, &version))?;
        match progress.state.due(now()) {
            Due::Now => {}
            due => {
                say(&format!("{tag}: {}", standing(&progress, &due)));
                tell_if_stopped(&mut progress);
                return Ok(0);
            }
        }
        progress.begin()?;
        say(&format!("{tag}: attempt {}", progress.state.attempts));
        let progress = chosen.get_or_init(|| Mutex::new(progress));
        let result = self.attempt(&version, &tag, signers, &dir, progress);
        let mut progress = lock(progress);
        match result {
            Ok(sha) => {
                progress.done()?;
                say(&format!("{tag}: {}", standing(&progress, &Due::Done)));
                if let Err(error) = disk::prune(&dir, &sha) {
                    say(&format!("could not delete old packages: {error:#}"));
                }
                Ok(0)
            }
            Err(error) => {
                progress.fail(&error)?;
                failed(&mut progress);
                Ok(1)
            }
        }
    }

    /// From the tag to the started workflow, over whatever an earlier attempt
    /// has finished. Answers the release's commit.
    fn attempt(
        &self,
        version: &Version,
        tag: &str,
        signers: &Path,
        dir: &Path,
        progress: &Mutex<Progress>,
    ) -> Result<String> {
        let root = env::current_dir()?;
        let clone = tempfile::Builder::new()
            .prefix(disk::CLONE)
            .tempdir_in(dir)?;
        let tree = clone.path();
        // The checkout's objects save a full download. The tag and main come
        // from GitHub, never from whatever the checkout calls so. Asked for
        // by name, `--local` would refuse a checkout on another volume.
        run(tag::git(&root)
            .args(["clone", "--quiet", "--no-checkout", "--no-tags"])
            .arg(&root)
            .arg(tree))?;
        run(tag::git(tree)
            .args(["fetch", "--quiet", "--no-tags", github::URL])
            .arg("+refs/heads/main:refs/remotes/origin/main")
            .arg(format!("+refs/tags/{tag}:refs/tags/{tag}")))?;
        let sha = tag::verify(tree, signers, version, &github::tag_object(tag)?)?;

        let files = releases::files(&sha);
        let assets = github::draft()?;
        let held = releases::held(&assets, &files);
        let handed_over = match held {
            [Some(apk), Some(_)] => {
                let record = github::record(&files[1])?;
                releases::handed_over(apk, &record, &sha, version, &self.certificate)
            }
            _ => false,
        };
        if handed_over {
            say(&format!("{tag}: the signed package is in the draft"));
        } else {
            let signed = dir.join(&sha).join("android");
            let local = files.each_ref().map(|name| {
                let file = signed.join(name);
                file.is_file().then(|| output::digest(&file)).transpose()
            });
            let [apk, record] = local;
            releases::room(held, &[apk?, record?])?;
            // Both cargo and the tag's own tools work in the current directory.
            env::set_current_dir(tree)?;
            let sent = self.package(version, &sha, dir, progress);
            env::set_current_dir(&root)?;
            sent?;
        }

        lock(progress).enter(Stage::Dispatch)?;
        if github::has_branch(tag)? {
            return stop(format!("there is a branch named {tag} on GitHub"));
        }
        github::dispatch(tag, &self.certificate)?;
        Ok(sha)
    }

    /// Builds, signs and uploads the package of `sha`, in the clone.
    fn package(
        &self,
        version: &Version,
        sha: &str,
        dir: &Path,
        progress: &Mutex<Progress>,
    ) -> Result<()> {
        let git = || tag::git(Path::new("."));
        run(git().args(["checkout", "--quiet", "--detach", sha]))?;
        ensure!(commit_by(git)? == sha, "the clone is not at the release");
        lock(progress).enter(Stage::Build)?;
        run(child("cargo")
            .args(["build", "--locked", "--quiet", "--profile", "tools"])
            .args(["-p", "baylee-dev", "-p", "baylee-tools"])
            .args(["--bin", "baylee-dev", "--bin", "baylee-tools"]))?;
        let sdk = Sdk::load()?;
        let place = dir.join(sha);
        let signed = place.join("android");
        if !signed.try_exists()? && !place.join(PREPARED).try_exists()? {
            let [emulator, adb] = device_tools(&sdk)?;
            let _device = emulator::boot(&emulator, &adb, &self.avd)?;
            run(child("target/tools/baylee-dev")
                .args(["mobile-release", "android", "--device", emulator::SERIAL])
                .arg("--output")
                .arg(dir))?;
        }
        ensure!(commit_by(git)? == sha, "the clone moved during the build");

        lock(progress).enter(Stage::Sign)?;
        sign_local(false, sha, dir, Some(&self.certificate))?;
        let [apk, record] = releases::files(sha).map(|name| signed.join(name));
        let record: Value = serde_json::from_slice(&fs::read(record)?)?;
        let digest = format!("sha256:{}", output::digest(&apk)?);
        if !releases::handed_over(&digest, &record, sha, version, &self.certificate) {
            return stop("the signed package is not what its record says");
        }
        // The record is only a file. This asks the APK itself.
        let certificate = signing::verify(&sdk, &apk, false)
            .or_else(|error| stop(format!("the APK does not verify: {error:#}")))?;
        if certificate != self.certificate {
            return stop(format!("the APK is signed with {certificate}"));
        }

        lock(progress).enter(Stage::Upload)?;
        run(child("target/tools/baylee-tools")
            .args(["release", "android-upload"])
            .arg(dir))
    }
}

/// The SDK's `emulator` and `adb`.
pub(super) fn device_tools(sdk: &Sdk) -> Result<[PathBuf; 2]> {
    let home = sdk
        .environment
        .iter()
        .find(|(key, _)| key == "ANDROID_HOME");
    let home = Path::new(&home.context("no Android SDK")?.1);
    Ok(["emulator/emulator", "platform-tools/adb"].map(|tool| home.join(tool)))
}

/// Where a release stands, in words.
pub(super) fn standing(progress: &Progress, due: &Due) -> String {
    let state = &progress.state;
    let error = state.last_error.as_deref().unwrap_or_default();
    let last = format!(
        "attempt {} failed at {:?}: {error}",
        state.attempts, state.stage
    );
    match due {
        Due::Now if state.attempts == 0 => "not tried yet".into(),
        Due::Now => format!("{last}; due again"),
        Due::Later(next) => format!("{last}; next try {}", utc(*next)),
        Due::Stopped => format!("{last}; stopped until --retry"),
        Due::Done => "handed over; android.yml adds the APK to the release".into(),
    }
}

fn failed(progress: &mut Progress) {
    let due = progress.state.due(now());
    say(&format!("{}: {}", progress.tag(), standing(progress, &due)));
    tell_if_stopped(progress);
}

/// Ends what `root`, a run past its limit, has started, and says so.
fn overdue(progress: Option<&mut Progress>, root: u32) {
    if let Err(error) = kill_descendants(root) {
        say(&format!("could not end the build: {error:#}"));
    }
    if let Some(progress) = progress {
        failed(progress);
    }
}

/// One notification for a release that needs the owner.
fn tell_if_stopped(progress: &mut Progress) {
    if progress.state.told || progress.state.due(now()) != Due::Stopped {
        return;
    }
    let error = progress.state.last_error.as_deref().unwrap_or_default();
    let told = capture(child("osascript").args([
        "-e",
        "on run argv",
        "-e",
        "display notification (item 2 of argv) with title (item 1 of argv)",
        "-e",
        "end run",
        &format!("Android package of Baylee {}: stopped", progress.tag()),
        error,
    ]));
    progress.state.told = told.is_ok();
    if let Err(error) = told.and_then(|_| progress.save()) {
        say(&format!("could not notify: {error:#}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        process::{Command, Stdio},
        time::Instant,
    };

    /// The shell stands for the run, its `sleep` for a build that hangs.
    #[test]
    fn a_run_past_its_limit_leaves_no_build_behind() {
        let mut root = Command::new("sh")
            .args(["-c", "sleep 60; :"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let start = Instant::now();
        // The first calls may come before the `sleep`.
        while root.try_wait().unwrap().is_none() {
            assert!(start.elapsed().as_secs() < 30, "the build still runs");
            overdue(None, root.id());
        }
    }
}
