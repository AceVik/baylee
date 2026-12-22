//! The agent's own headless device. Its port is nobody else's.
use super::children::{capture, child};
use anyhow::{Result, ensure};
use std::{
    path::Path,
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

const PORT: &str = "5580";
pub(super) const SERIAL: &str = "emulator-5580";
/// How long a device gets to shut down when asked to.
const GRACE: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 20 });

pub(super) struct Emulator<'a> {
    device: Child,
    adb: &'a Path,
}

impl Drop for Emulator<'_> {
    fn drop(&mut self) {
        ask_to_stop(self.adb);
        if !until(GRACE, || {
            self.device.try_wait().is_ok_and(|ended| ended.is_some())
        }) {
            let _ = self.device.kill();
        }
        let _ = self.device.wait();
    }
}

fn adb(adb: &Path) -> Command {
    let mut adb = child(adb);
    adb.args(["-s", SERIAL]);
    adb
}

fn ask_to_stop(path: &Path) {
    let _ = adb(path)
        .args(["emu", "kill"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn until(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    while !done() {
        if start.elapsed() > limit {
            return false;
        }
        sleep(Duration::from_millis(200));
    }
    true
}

/// Starts `avd` read-only. A device a killed run left on the port is asked
/// to stop once.
pub(super) fn boot<'a>(emulator: &Path, adb_path: &'a Path, avd: &str) -> Result<Emulator<'a>> {
    let busy = || {
        let devices = capture(child(adb_path).arg("devices"));
        devices.map_or(true, |list| list.contains(SERIAL))
    };
    if busy() {
        ask_to_stop(adb_path);
        ensure!(until(GRACE, || !busy()), "port {PORT} is in use");
    }
    let mut emulator = Emulator {
        device: child(emulator)
            .args(["-avd", avd, "-port", PORT, "-read-only"])
            .args(["-no-window", "-no-audio", "-no-snapshot"])
            .spawn()?,
        adb: adb_path,
    };
    let mut ended = false;
    let booted = until(Duration::from_secs(240), || {
        ended = !matches!(emulator.device.try_wait(), Ok(None));
        let state = adb(adb_path)
            .args(["shell", "getprop", "sys.boot_completed"])
            .output();
        ended || state.is_ok_and(|out| out.stdout.trim_ascii() == b"1")
    });
    ensure!(booted && !ended, "the emulator {avd} did not start");
    Ok(emulator)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt as _, path::PathBuf};

    /// An SDK of two scripts. The device runs while `running` exists, and adb
    /// removes it on `emu kill` if the device `obeys`.
    fn sdk(dir: &Path, obeys: bool) -> [PathBuf; 2] {
        let running = dir.join("running");
        let running = running.display();
        let kill = if obeys {
            format!("rm -f '{running}'")
        } else {
            "true".into()
        };
        [
            (
                "emulator",
                format!("echo \"$@\" > '{running}'\nwhile [ -e '{running}' ]; do sleep 0.1; done"),
            ),
            (
                "adb",
                format!(
                    "case \"$*\" in *'emu kill') echo asked >> '{}'; {kill};;\n\
                     devices) [ ! -e '{running}' ] || echo '{SERIAL} device';;\n\
                     *) [ ! -e '{running}' ] || echo 1;; esac",
                    dir.join("asked").display()
                ),
            ),
        ]
        .map(|(name, script)| {
            let path = dir.join(name);
            fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
            path
        })
    }

    #[test]
    fn the_device_is_asked_to_stop_and_does() {
        let dir = tempfile::tempdir().unwrap();
        let [emulator, adb] = sdk(dir.path(), true);
        let running = dir.path().join("running");
        // What a killed run left on the port goes first.
        fs::write(&running, "").unwrap();
        let device = boot(&emulator, &adb, "Release").unwrap();
        let args = fs::read_to_string(&running).unwrap();
        assert!(args.starts_with("-avd Release -port 5580 -read-only"));
        drop(device);
        assert!(!running.exists());
        let asked = fs::read_to_string(dir.path().join("asked")).unwrap();
        assert_eq!(asked, "asked\nasked\n");
    }

    #[test]
    fn a_device_that_ignores_the_request_is_killed() {
        let dir = tempfile::tempdir().unwrap();
        let [emulator, adb] = sdk(dir.path(), false);
        let (tell, stopped) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            drop(boot(&emulator, &adb, "Release").unwrap());
            tell.send(()).unwrap();
        });
        let stopped = stopped.recv_timeout(Duration::from_secs(60));
        assert!(stopped.is_ok(), "still waiting for the device");
        assert!(dir.path().join("running").exists(), "it never obeyed");
    }

    #[test]
    fn a_busy_port_is_refused_after_one_request() {
        let dir = tempfile::tempdir().unwrap();
        let [emulator, adb] = sdk(dir.path(), false);
        fs::write(dir.path().join("running"), "").unwrap();
        let refused = boot(&emulator, &adb, "Release").err().unwrap();
        assert_eq!(refused.to_string(), "port 5580 is in use");
        let asked = fs::read_to_string(dir.path().join("asked")).unwrap();
        assert_eq!(asked, "asked\n");
    }
}
