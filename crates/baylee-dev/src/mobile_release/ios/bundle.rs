//! Package assets beside the executable where Bevy looks for them. Let Xcode
//! generate the device-specific icon renditions and their matching plist keys.

use super::{Kind, Package, run, write_plist};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::Command;

const MIN_IOS: &str = "16.0";
const EXECUTABLE: &str = "baylee-client";

pub(super) fn prepare(input: &Package<'_>, app: &Path, id: &str) -> Result<()> {
    fs::create_dir_all(app)?;
    let executable = app.join(EXECUTABLE);
    fs::copy(input.binary, &executable)?;
    let arch = run(
        Command::new("/usr/bin/xcrun")
            .args(["lipo", "-archs"])
            .arg(&executable),
        "inspect iOS executable architecture",
    )?;
    let build = run(
        Command::new("/usr/bin/xcrun")
            .args(["vtool", "-show-build"])
            .arg(&executable),
        "inspect Mach-O platform",
    )?;
    ensure!(
        std::str::from_utf8(&arch)?.trim() == "arm64"
            && device_platform(std::str::from_utf8(&build)?),
        "expected an arm64 iPhoneOS executable targeting iOS {MIN_IOS}"
    );
    super::super::resources(&app.join("assets"))?;
    let icons = compile_icons(input.work, app)?;
    let mut info = metadata(id, input.version, input.build, input.kind == Kind::Training);
    for key in ["CFBundleIcons", "CFBundleIcons~ipad"] {
        ensure!(icons[key].is_object(), "actool did not supply {key}");
        info[key] = icons[key].clone();
    }
    write_plist(&app.join("Info.plist"), &info)
}

fn device_platform(build: &str) -> bool {
    let field = |key| {
        build
            .lines()
            .find_map(|line| line.trim().strip_prefix(key).map(str::trim))
    };
    field("platform ") == Some("IOS") && field("minos ") == Some(MIN_IOS)
}

fn compile_icons(work: &Path, app: &Path) -> Result<Value> {
    let catalog = work.join("App.xcassets");
    let icons = catalog.join("AppIcon.appiconset");
    fs::create_dir_all(&icons)?;
    let info = json!({"author": "xcode", "version": 1});
    fs::write(
        catalog.join("Contents.json"),
        json!({"info": info}).to_string(),
    )?;
    fs::write(
        icons.join("Contents.json"),
        json!({
            "info": info,
            "images": [{
                "filename": "AppIcon.png", "idiom": "universal", "platform": "ios", "size": "1024x1024"
            }]
        }).to_string(),
    )?;
    run(
        Command::new("/usr/bin/sips")
            .args([
                "-z",
                "1024",
                "1024",
                "crates/baylee-client/assets/brand/baylee-icon.png",
                "--out",
            ])
            .arg(icons.join("AppIcon.png")),
        "prepare Baylee iOS app icon",
    )?;
    let partial = work.join("icons.plist");
    run(
        Command::new("/usr/bin/xcrun")
            .args(["actool", "--compile"])
            .arg(app)
            .args([
                "--platform",
                "iphoneos",
                "--minimum-deployment-target",
                MIN_IOS,
                "--target-device",
                "iphone",
                "--target-device",
                "ipad",
                "--app-icon",
                "AppIcon",
                "--output-partial-info-plist",
            ])
            .arg(&partial)
            .arg(catalog),
        "compile iOS icon catalog using Xcode actool",
    )?;
    let json = run(
        Command::new("/usr/bin/plutil")
            .args(["-convert", "json", "-o", "-"])
            .arg(partial),
        "read compiled icon metadata",
    )?;
    serde_json::from_slice(&json).context("read iOS icon keys")
}

fn metadata(id: &str, version: &str, build: u32, training: bool) -> Value {
    let landscape = [
        "UIInterfaceOrientationLandscapeLeft",
        "UIInterfaceOrientationLandscapeRight",
    ];
    json!({
        "CFBundleExecutable": EXECUTABLE,
        "CFBundleIdentifier": id,
        "CFBundleName": "Baylee",
        "CFBundleDisplayName": if training { "Baylee PGO" } else { "Baylee" },
        "CFBundlePackageType": "APPL",
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleShortVersionString": version,
        "CFBundleVersion": build.to_string(),
        "CFBundleSupportedPlatforms": ["iPhoneOS"],
        "MinimumOSVersion": MIN_IOS,
        "LSRequiresIPhoneOS": true,
        "UIDeviceFamily": [1, 2],
        "UILaunchScreen": {},
        "UIRequiredDeviceCapabilities": ["arm64"],
        "UISupportedInterfaceOrientations": landscape,
        "UISupportedInterfaceOrientations~ipad": landscape,
        "UIRequiresFullScreen": true,
        "UIStatusBarHidden": true,
        "UIApplicationSupportsIndirectInputEvents": true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_simulator_and_wrong_deployment_target() {
        assert!(device_platform(
            " platform IOS\n    minos 16.0\n   sdk 27.1.1"
        ));
        assert!(!device_platform(" platform IOSSIMULATOR\n    minos 16.0"));
        assert!(!device_platform(" platform IOS\n    minos 18.0"));
    }

    #[test]
    fn device_metadata_matches_the_release_and_training_stays_distinct() {
        let distribution = metadata("org.example.client", "0.4.0", 18, false);
        assert_eq!(distribution["CFBundleShortVersionString"], "0.4.0");
        assert_eq!(distribution["CFBundleVersion"], "18");
        assert_eq!(
            distribution["CFBundleSupportedPlatforms"],
            json!(["iPhoneOS"])
        );
        assert_eq!(distribution["UIDeviceFamily"], json!([1, 2]));
        assert_eq!(distribution["CFBundleDisplayName"], "Baylee");
        let training = metadata("org.example.client.pgo", "0.4.0", 18, true);
        assert_eq!(training["CFBundleDisplayName"], "Baylee PGO");
    }
}
