//! `--check`: whether an unattended run would find what it needs.
use super::{
    children::{ADDRESSES, capture, child},
    follow::{Job, device_tools, directory, standing},
    github,
    state::{Progress, now},
    tag,
};
use crate::mobile_release::android::{Sdk, preflight, signing};
use anyhow::{Context, Result, ensure};

/// Prints every check and answers the exit code.
pub(super) fn report(job: &Job) -> i32 {
    let mut checks = vec![
        ("GitHub sign-in", github::signed_in().map(|()| "yes".into())),
        ("release", candidate(job)),
        ("tag signers", signers(job)),
        ("Android SDK", preflight(None).map(|()| "complete".into())),
        ("client addresses", addresses()),
        ("emulator", device(&job.avd)),
        ("keystore", signing::release_store_path()),
    ];
    if job.keychain {
        let key = Sdk::load().and_then(|sdk| signing::preflight_keychain(&sdk, &job.certificate));
        let key = key.map(|()| "has the pinned certificate".into());
        checks.push(("release key", key));
    }
    let mut code = 0;
    for (what, result) in checks {
        match result {
            Ok(found) => println!("ok      {what}: {found}"),
            Err(error) => {
                println!("FAILED  {what}: {error:#}");
                code = 1;
            }
        }
    }
    code
}

fn candidate(job: &Job) -> Result<String> {
    let Some(version) = github::latest(&job.after)? else {
        return Ok("no newer one needs an APK".into());
    };
    let progress = Progress::load(Progress::file(&directory()?, &version))?;
    let due = progress.state.due(now());
    Ok(format!("v{version}, {}", standing(&progress, &due)))
}

fn signers(job: &Job) -> Result<String> {
    let file = job.signers.as_deref();
    let file = file.context("name the file with --signers, as a run needs it")?;
    Ok(tag::signers(file)?.display().to_string())
}

/// A client built without them can send no report before it is signed in.
pub(super) fn addresses() -> Result<String> {
    let found = ADDRESSES.map(|key| std::env::var(key).with_context(|| format!("set {key}")));
    let [feedback, report] = found;
    Ok(format!("{}, {}", feedback?, report?))
}

fn device(avd: &str) -> Result<String> {
    let [emulator, adb] = device_tools(&Sdk::load()?)?;
    ensure!(adb.is_file(), "missing {}", adb.display());
    let list = capture(child(&emulator).arg("-list-avds"))
        .with_context(|| format!("asking {}", emulator.display()))?;
    ensure!(list.lines().any(|name| name == avd), "no AVD named {avd}");
    Ok(avd.to_owned())
}
