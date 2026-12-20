//! Physical iOS devices only. `BAYLEE_IOS_TEAM` and `BAYLEE_IOS_BUNDLE` name the
//! Apple team and base app ID. `BAYLEE_IOS_PROFILE` points to an explicit Ad Hoc
//! mobileprovision and `BAYLEE_IOS_IDENTITY` is the public 40-hex certificate
//! fingerprint of a valid distribution identity in the local signing keychain.
//! Training adds `.pgo` to the bundle ID and uses `BAYLEE_IOS_TRAIN_PROFILE` and
//! `BAYLEE_IOS_TRAIN_IDENTITY` (development profile and certificate). Only that
//! training app may be installed, on the registered UDID specified by the user.
//! The IPA embeds the signed device list. Keep it on a private delivery channel.

mod bundle;
mod device;
mod profile;

use super::{Kind, Package};
use anyhow::{Context, Result, ensure};
use profile::Signing;
use serde_json::Value;
use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

pub(super) fn preflight(device: &str) -> Result<()> {
    ensure!(
        cfg!(target_os = "macos"),
        "iOS signing requires macOS and Xcode"
    );
    Signing::load(true, Some(device))?;
    Signing::load(false, None)?;
    Ok(())
}

pub(super) fn package(input: &Package<'_>) -> Result<()> {
    ensure!(
        cfg!(target_os = "macos"),
        "iOS signing requires macOS and Xcode"
    );
    ensure!(!input.output.try_exists()?, "iOS output already exists");
    let signing = Signing::load(input.kind == Kind::Training, input.device)?;
    let app = input.work.join("Payload/Baylee.app");
    bundle::prepare(input, &app, &signing.bundle)?;
    fs::write(app.join("embedded.mobileprovision"), &signing.profile)?;
    let rights = input.work.join("Entitlements.plist");
    write_plist(&rights, &signing.entitlements)?;
    run(
        Command::new("/usr/bin/codesign")
            .args([
                "--force",
                "--sign",
                &signing.identity,
                "--generate-entitlement-der",
            ])
            .arg("--entitlements")
            .arg(rights)
            .arg(&app),
        "sign iOS app with the selected Apple identity",
    )?;
    verify(&app, &signing)?;
    let artifact = if input.kind == Kind::Training {
        device::train(input, &app, &signing.bundle)?
    } else {
        let archive = input.work.join("Baylee.ipa");
        let unpacked = input.work.join("unpacked");
        run(
            Command::new("/usr/bin/ditto")
                .args(["-c", "-k", "--norsrc", "--noextattr", "--keepParent"])
                .arg(input.work.join("Payload"))
                .arg(&archive),
            "create iOS archive",
        )?;
        run(
            Command::new("/usr/bin/ditto")
                .args(["-x", "-k", "--norsrc", "--noextattr"])
                .arg(&archive)
                .arg(&unpacked),
            "unpack iOS archive for verification",
        )?;
        verify(&unpacked.join("Payload/Baylee.app"), &signing)?;
        archive
    };
    publish(&artifact, input.output)
}

fn publish(source: &Path, output: &Path) -> Result<()> {
    let mut src = File::open(source)?;
    let mut dst = File::create_new(output)?;
    if let Err(err) = io::copy(&mut src, &mut dst).and_then(|_| dst.sync_all()) {
        drop(dst);
        let _ = fs::remove_file(output);
        return Err(err.into());
    }
    Ok(())
}

fn verify(app: &Path, signing: &Signing) -> Result<()> {
    // Bind verification to the requested leaf, team, identifier and Apple
    // trust anchor. A valid local ad-hoc (codesign -s -) seal cannot pass.
    let requirement = format!(
        r#"=anchor apple generic and identifier "{}" and certificate leaf = H"{}" and certificate leaf[subject.OU] = "{}""#,
        signing.bundle, signing.identity, signing.team
    );
    run(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--strict", "--test-requirement", &requirement])
            .arg(app),
        "verify iOS code signature, certificate and team",
    )?;
    let xml = run(
        Command::new("/usr/bin/codesign")
            .args(["--display", "--entitlements", "-", "--xml"])
            .arg(app),
        "extract iOS entitlements",
    )?;
    let json = feed(
        Command::new("/usr/bin/plutil").args(["-convert", "json", "-o", "-", "-"]),
        &xml,
        "read signed iOS entitlements",
    )?;
    ensure!(
        serde_json::from_slice::<Value>(&json)? == signing.entitlements
            && fs::read(app.join("embedded.mobileprovision"))? == signing.profile,
        "signed iOS entitlements or provisioning profile changed"
    );
    Ok(())
}

fn write_plist(path: &Path, contents: &Value) -> Result<()> {
    fs::write(path, serde_json::to_vec(contents)?)?;
    run(
        Command::new("/usr/bin/plutil")
            .args(["-convert", "xml1"])
            .arg(path),
        "write iOS property list",
    )?;
    Ok(())
}

// Tool output may contain device IDs, identities, or provisioned capabilities.
// Never interpolate a command or its output into an error or the build log.
fn native(cmd: &mut Command) -> &mut Command {
    // Keep other platforms' signing credentials and DEVICECTL_CHILD_*
    // variables out of all spawned tools.
    cmd.env_clear().env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin");
    for key in ["HOME", "USER", "LOGNAME", "TMPDIR", "DEVELOPER_DIR"] {
        if let Some(value) = env::var_os(key) {
            cmd.env(key, value);
        }
    }
    cmd
}

fn run(cmd: &mut Command, step: &str) -> Result<Vec<u8>> {
    let result = native(cmd).output().with_context(|| step.to_owned())?;
    ensure!(result.status.success(), "{step} failed ({})", result.status);
    Ok(result.stdout)
}

fn feed(cmd: &mut Command, data: &[u8], step: &str) -> Result<Vec<u8>> {
    let mut child = native(cmd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| step.to_owned())?;
    let write = child.stdin.take().context("missing stdin")?.write_all(data);
    let result = child.wait_with_output()?;
    ensure!(result.status.success(), "{step} failed ({})", result.status);
    write?;
    Ok(result.stdout)
}
