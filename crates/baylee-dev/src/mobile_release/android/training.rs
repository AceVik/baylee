//! A fresh, randomly named installation is the ownership boundary. Never
//! clear a package or terminate an emulator another task might be using.
use super::{ABI, ACTIVITY, Package, Sdk, checked};
use anyhow::{Context, Result, ensure};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const RAW: &str = "files/baylee.profraw";

fn valid_serial(name: &str) -> bool {
    if let Some(port) = name.strip_prefix("emulator-") {
        return port
            .parse::<u16>()
            .is_ok_and(|p| p > 0 && port == p.to_string());
    }
    // A concrete hardware serial, never a transport selector, wildcard or
    // network address. Always pass the selection to adb via -s.
    name.len() <= 128
        && name
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

fn adb(sdk: &Sdk, serial: &str) -> Command {
    let mut adb = sdk.command("adb");
    adb.args(["-s", serial]);
    adb
}

pub(super) fn preflight(sdk: &Sdk, device: &str) -> Result<()> {
    ensure!(
        valid_serial(device),
        "select an explicit Android hardware or emulator serial"
    );
    let query = |args: &[&str]| checked(adb(sdk, device).args(args));
    ensure!(
        query(&["get-serialno"])?.trim() == device,
        "the connected Android serial changed"
    );
    ensure!(
        query(&["shell", "getprop", "ro.product.cpu.abi"])?.trim() == ABI,
        "select an Android arm64 device"
    );
    ensure!(
        query(&["shell", "am", "get-current-user"])?.trim() == "0",
        "select the primary Android user before training"
    );
    if device.starts_with("emulator-") {
        ensure!(
            query(&["shell", "getprop", "ro.kernel.qemu"])?.trim() == "1"
                || query(&["shell", "getprop", "ro.boot.qemu"])?.trim() == "1",
            "expected an Android emulator"
        );
    }
    Ok(())
}

pub(super) fn collect(sdk: &Sdk, input: &Package<'_>, id: &str, apk: &Path) -> Result<PathBuf> {
    let mut session = Session {
        sdk,
        serial: input.device.context("missing Android device")?,
        id,
        installed: false,
    };
    session.install(apk)?;
    let raw = input.work.join("baylee.profraw");
    let result = session.run(&raw);
    session.cleanup()?;
    result?;
    Ok(raw)
}

struct Session<'a> {
    sdk: &'a Sdk,
    serial: &'a str,
    id: &'a str,
    installed: bool,
}

// ActivityManager's wait covers presentation of the first frame. A cold
// NativeActivity can still be starting the renderer after that deadline.
// The only proof of completion is the game's atomically published profile.
fn launch_accepted(report: &str, component: &str) -> bool {
    let field = |key| {
        report
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .map(str::trim)
    };
    !report.lines().any(|line| line.starts_with("Error"))
        && match field("Status:") {
            Some("ok") => true,
            Some("timeout") => field("Activity:") == Some(component),
            _ => false,
        }
}

impl Session<'_> {
    fn adb(&self) -> Command {
        adb(self.sdk, self.serial)
    }

    fn shell(&self, args: &[&str]) -> Result<String> {
        checked(self.adb().arg("shell").args(args))
    }

    fn absent(&self) -> Result<()> {
        let packages = self.shell(&["pm", "list", "packages", "-u", self.id])?;
        ensure!(
            packages.trim().is_empty(),
            "training package {} is present",
            self.id
        );
        Ok(())
    }

    fn install(&mut self, apk: &Path) -> Result<()> {
        preflight(self.sdk, self.serial)?;
        self.absent()?;
        // Incremental installs can SIGBUS when the GPU first touches a
        // missing page. -t allows test-only APKs and -R forbids replacement.
        checked(
            self.adb()
                .args(["install", "--no-incremental", "--user", "0", "-t", "-R"])
                .arg(apk),
        )
        .context("installing the Android training APK")?;
        self.installed = true;
        Ok(())
    }

    fn run(&self, destination: &Path) -> Result<()> {
        let component = format!("{}/{ACTIVITY}", self.id);
        let launch = self.shell(&["am", "start", "-W", "-n", &component])?;
        ensure!(
            launch_accepted(&launch, &component),
            "Android training did not start: {launch}"
        );
        let start = Instant::now();
        let size = loop {
            let stat = self
                .adb()
                .args(["shell", "run-as", self.id, "stat", "-c", "%s", RAW])
                .output()?;
            if stat.status.success() {
                break std::str::from_utf8(&stat.stdout)?.trim().parse::<u64>()?;
            }
            ensure!(
                crate::run::text(&stat).contains("No such file"),
                "cannot query the training profile: {}",
                crate::run::text(&stat)
            );
            ensure!(
                start.elapsed() < Duration::from_secs(600),
                "Android PGO capture timed out"
            );
            thread::sleep(Duration::from_secs(2));
        };
        ensure!(
            (8..=1024 * 1024 * 1024).contains(&size),
            "unexpected Android profile size: {size}"
        );
        let file = File::create_new(destination)?;
        let result = self
            .adb()
            .args(["exec-out", "run-as", self.id, "cat", RAW])
            .stdout(file)
            .output()?;
        let mut raw = File::open(destination)?;
        ensure!(
            result.status.success() && raw.metadata()?.len() == size,
            "incomplete Android profile transfer"
        );
        let mut magic = [0; 8];
        raw.read_exact(&mut magic)?;
        ensure!(
            &magic == b"\x81rforpl\xff",
            "expected a little-endian 64-bit LLVM raw profile"
        );
        Ok(())
    }

    fn cleanup(&mut self) -> Result<()> {
        if self.installed {
            // Uninstallation kills the app too, including if force-stop failed.
            let _ = self.shell(&["am", "force-stop", self.id]);
            checked(self.adb().args(["uninstall", self.id]))
                .with_context(|| format!("uninstalling {} on {}", self.id, self.serial))?;
            self.installed = false;
            self.absent()?;
            let processes = self.shell(&["ps", "-A", "-o", "NAME"])?;
            ensure!(
                !processes.lines().any(|name| name.trim() == self.id),
                "Android training app still running"
            );
        }
        Ok(())
    }
}

impl Drop for Session<'_> {
    fn drop(&mut self) {
        if let Err(error) = self.cleanup() {
            eprintln!("Android training cleanup failed: {error:#}");
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_slow_first_frame_may_only_delay_the_expected_training_activity() {
        let activity = "app.test.pgo/app.baylee.client.BayleeActivity";
        let timeout = format!(
            "Status: timeout\r\nLaunchState: UNKNOWN (-1)\r\nActivity: {activity}\r\nWaitTime: 19747\r\nComplete"
        );
        assert!(super::launch_accepted(&timeout, activity));
        assert!(!super::launch_accepted(&timeout, "unrelated"));
        assert!(!super::launch_accepted("Status: timeout", activity));
        assert!(!super::launch_accepted(
            "Error: not started\nStatus: ok",
            activity
        ));
        assert!(super::launch_accepted("Status: ok", activity));
    }

    use super::*;

    #[test]
    fn only_a_specific_device_can_run_training() {
        assert!(valid_serial("emulator-5554"));
        assert!(valid_serial("ABC123"));
        for device in [
            "",
            "-d",
            "*",
            "emulator-0",
            "emulator-65536",
            "emulator-+5554",
            "emulator-5554 -d",
            "127.0.0.1:5555",
        ] {
            assert!(!valid_serial(device));
        }
    }
}
