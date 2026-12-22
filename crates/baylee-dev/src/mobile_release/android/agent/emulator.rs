//! The agent's own headless device.
use super::{SERIAL, capture};
use anyhow::{Context, Result, ensure};
use std::{
    path::Path,
    process::{Child, Command},
    time::{Duration, Instant},
};

pub(super) struct Emulator(Child);
impl Drop for Emulator {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub(super) fn boot(avd: &str) -> Result<Emulator> {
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
