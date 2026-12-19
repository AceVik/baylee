//! Install only the isolated training bundle. Refuse to replace an app that
//! predates this run, even if it looks like a previous training installation.

use super::{Kind, Package, native, run};
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

pub(super) fn train(input: &Package<'_>, app: &Path, bundle: &str) -> Result<PathBuf> {
    ensure!(
        input.kind == Kind::Training && bundle.rsplit('.').next() == Some("pgo"),
        "expected isolated training app"
    );
    let device = input.device.context("missing training iPhone UDID")?;
    let session = Training { device, bundle };
    ensure!(
        session.is_absent()?,
        "the training bundle is already installed, refusing to replace its data"
    );
    run(
        session.command(["install", "app"], "120").arg(app),
        "install isolated training app on the paired, unlocked iPhone",
    )?;
    // Do not return out of this scope before uninstalling, even on a launch
    // error, transfer error or timeout. Never remove an existing installation.
    let result = session.collect(&input.work.join("device.profraw"));
    run(
        session.command(["uninstall", "app"], "60").arg(bundle),
        "uninstall temporary iOS training app",
    )?;
    ensure!(
        session.is_absent()?,
        "training app still present after uninstall"
    );
    result
}

struct Training<'a> {
    device: &'a str,
    bundle: &'a str,
}

impl Training<'_> {
    fn command(&self, action: [&str; 2], timeout: &str) -> Command {
        let mut cmd = Command::new("/usr/bin/xcrun");
        cmd.args(["devicectl", "device"]).args(action).args([
            "--device",
            self.device,
            "--timeout",
            timeout,
        ]);
        cmd
    }

    fn is_absent(&self) -> Result<bool> {
        let bytes = run(
            self.command(["info", "apps"], "30").args([
                "--include-default-apps",
                "--include-app-clips",
                "--bundle-id",
                self.bundle,
                "--json-output",
                "-",
            ]),
            "check installed apps on the paired iPhone",
        )?;
        absent(&bytes)
    }

    fn collect(&self, local: &Path) -> Result<PathBuf> {
        run(
            self.command(["process", "launch"], "30").args([
                "--environment-variables",
                "{}",
                self.bundle,
            ]),
            "launch synthetic iOS training (check pairing and Developer Mode)",
        )?;
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(300) {
            // The app renames its profile atomically. A failed transfer can
            // still leave a partial local file, so discard that between tries.
            if local.try_exists()? {
                fs::remove_file(local)?;
            }
            let copy = native(&mut self.command(["copy", "from"], "20"))
                .args([
                    "--domain-type",
                    "appDataContainer",
                    "--domain-identifier",
                    self.bundle,
                    "--source",
                    "Documents/baylee.profraw",
                    "--destination",
                ])
                .arg(local)
                .output()
                .context("run devicectl to fetch iOS profile")?;
            if copy.status.success() {
                let mut magic = [0; 8];
                fs::File::open(local)?.read_exact(&mut magic)?;
                ensure!(
                    magic == *b"\x81rforpl\xff",
                    "invalid 64-bit LLVM raw profile from iOS"
                );
                return Ok(local.to_owned());
            }
            thread::sleep(Duration::from_secs(3));
        }
        bail!(
            "timed out retrieving Documents/baylee.profraw, check connection and keep iPhone unlocked"
        )
    }
}

fn absent(bytes: &[u8]) -> Result<bool> {
    let report: Value = serde_json::from_slice(bytes)?;
    Ok(report["result"]["apps"]
        .as_array()
        .context("unrecognized devicectl apps report, refusing installation")?
        .is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_confirmed_empty_app_list_allows_installation() {
        assert!(absent(br#"{"result":{"apps":[]}}"#).unwrap());
        assert!(!absent(br#"{"result":{"apps":[{}]}}"#).unwrap());
        assert!(absent(br#"{"result":{}}"#).is_err());
        assert!(absent(br#"{"error":"device locked"}"#).is_err());
    }
}
