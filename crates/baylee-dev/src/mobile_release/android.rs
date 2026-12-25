//! Build a `NativeActivity` APK from exactly the library compiled with the
//! chosen PGO flags. The LAN/dev-control manifest belongs to cargo-apk.

#[cfg(any(all(test, unix), all(target_os = "macos", feature = "android-agent")))]
pub mod agent;
mod native;
mod signing;
mod training;

use super::{Kind, Options, Package, Platform, commit, output};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const RELEASE_ID: &str = "app.baylee.client";
const MIN_API: &str = "26";
const TARGET_API: &str = "35";
const ABI: &str = "arm64-v8a";
const ACTIVITY: &str = "android.app.NativeActivity";
/// The launcher icon, rendered from the painting (`cargo tools installers
/// art`).
const ICONS: &str = "scripts/installers/android/res";
/// Where a commit's unsigned package waits for `--send` or `--sign`, and its
/// name there.
pub(super) const PREPARED: &str = "android-unsigned";
pub(super) const UNSIGNED: &str = "unsigned.apk";

/// The tools, the debug key and, for a training, the device.
pub(super) fn preflight(device: Option<&str>) -> Result<()> {
    let sdk = Sdk::load()?;
    checked(sdk.tool("aapt2").arg("version"))?;
    for mut cmd in [
        sdk.command(sdk.llvm.join("bin/llvm-strip")),
        sdk.command(sdk.llvm.join("bin/llvm-readelf")),
        sdk.command("jar"),
    ] {
        checked(cmd.arg("--version"))?;
    }
    ensure!(
        sdk.tools
            .join(format!("zipalign{}", env::consts::EXE_SUFFIX))
            .is_file(),
        "missing Android zipalign"
    );
    signing::preflight_debug(&sdk)?;
    device.map_or(Ok(()), |device| training::preflight(&sdk, device))
}

pub(super) fn package(input: &Package<'_>) -> Result<()> {
    ensure!(
        input.build > 0 && i32::try_from(input.build).is_ok(),
        "Android versionCode must be a positive signed 32-bit integer"
    );
    ensure!(!input.output.try_exists()?, "Android output already exists");
    let sdk = Sdk::load()?;
    let id = if input.kind == Kind::Training {
        format!("{RELEASE_ID}.pgo.run{}", crate::secret::hex(12)?)
    } else {
        RELEASE_ID.to_owned()
    };
    let aligned = assemble(&sdk, input, &id)?;
    let artifact = if input.kind == Kind::Release {
        aligned
    } else {
        let signed = input.work.join("signed.apk");
        signing::sign(&sdk, &aligned, &signed, true, None)?;
        signed
    };
    check_alignment(&sdk, &artifact)?;
    let artifact = if input.kind == Kind::Training {
        training::collect(&sdk, input, &id, &artifact)?
    } else {
        artifact
    };
    // Work and output share a filesystem. An atomic link refuses to replace
    // another run's output even if it appeared during a long training run.
    fs::hard_link(artifact, input.output).context("publishing Android output")
}

fn check_alignment(sdk: &Sdk, apk: &Path) -> Result<()> {
    checked(sdk.tool("zipalign").args(["-c", "-P", "16", "4"]).arg(apk)).map(drop)
}

/// Signs the package built from HEAD with the release key, writes it and its
/// record to `<output>/<commit>/android` and sends both to the private
/// draft. A package signed before is sent again, not signed again.
pub(super) fn finish(args: &Options, destination: &Path) -> Result<i32> {
    sign_local(args.check, &commit()?, destination, None)?;
    if args.check {
        return Ok(0);
    }
    upload(&[], destination)
}

/// Sends the unsigned package built from HEAD to the private draft, where
/// `android.yml` signs it. It can be sent again as often as it takes.
pub(super) fn send(args: &Options, destination: &Path) -> Result<i32> {
    let (unsigned, _) = prepared(&commit()?, destination)?;
    if args.check {
        eprintln!("{} is ready to be sent", unsigned.display());
        return Ok(0);
    }
    upload(&["--unsigned"], destination)
}

/// The unsigned package of `sha` and its record, which has to describe it.
fn prepared(sha: &str, destination: &Path) -> Result<(PathBuf, Value)> {
    let place = destination.join(sha).join(PREPARED);
    let unsigned = place.join(UNSIGNED);
    ensure!(
        unsigned.is_file(),
        "nothing built from {sha}: run `mobile-release android` first"
    );
    let record = fs::read(place.join(output::record_name("android", sha)))?;
    let record: Value = serde_json::from_slice(&record)?;
    ensure!(
        record["commit"] == sha && record["sha256"] == output::digest(&unsigned)?,
        "the unsigned package differs from its build record"
    );
    Ok((unsigned, record))
}

/// Signs the package of `sha`, the commit of the current directory. With a
/// `pin` the password comes from the Keychain, and only the key with that
/// certificate signs.
fn sign_local(check: bool, sha: &str, destination: &Path, pin: Option<&str>) -> Result<()> {
    let signed = destination.join(sha).join("android");
    if !signed.try_exists()? {
        let sdk = Sdk::load()?;
        if pin.is_none() {
            signing::preflight_release(&sdk, !check)?;
        }
        let (unsigned, mut record) = prepared(sha, destination)?;
        if check {
            eprintln!("{} is ready to be signed", unsigned.display());
            return Ok(());
        }
        eprintln!(
            "Signing Baylee {} ({sha})",
            record["version"].as_str().unwrap_or_default()
        );
        let staged = tempfile::Builder::new()
            .prefix(".signed-")
            .tempdir_in(destination)?;
        let app = staged.path().join(format!("mobile-android-{sha}.apk"));
        let certificate = signing::sign(&sdk, &unsigned, &app, false, pin)?;
        check_alignment(&sdk, &app)?;
        record["bytes"] = app.metadata()?.len().into();
        record["sha256"] = output::digest(&app)?.into();
        record["certificate_sha256"] = certificate.into();
        let name = output::record_name("android", sha);
        output::write(&staged.path().join(name), &record)?;
        output::publish(staged, &signed)?;
        eprintln!("Signed and verified.");
    } else if check {
        eprintln!("{} is signed already", signed.display());
    }
    Ok(())
}

fn upload(kind: &[&str], destination: &Path) -> Result<i32> {
    // The release tool built beside this one, so nothing compiles now.
    let beside =
        env::current_exe()?.with_file_name(format!("baylee-tools{}", env::consts::EXE_SUFFIX));
    let mut upload = if beside.is_file() {
        Command::new(beside)
    } else {
        let mut cargo = crate::run::cargo();
        cargo.arg("tools");
        cargo
    };
    let status = upload
        .env_remove("BAYLEE_ANDROID_STORE_PASSWORD")
        .env_remove("BAYLEE_ANDROID_KEY_PASSWORD")
        .args(["release", "android-upload"])
        .args(kind)
        .arg(destination)
        .status()?;
    ensure!(
        status.success(),
        "the package is ready, but was not sent; run the same command again"
    );
    Ok(0)
}

/// A shipped crate is one unit of code, for speed at play. A trial build is
/// wanted soon, so the client's own crates are split there.
const QUICK: [&str; 8] = [
    "--config",
    "profile.dist.package.baylee-client.codegen-units=16",
    "--config",
    "profile.dist.package.baylee-client-table.codegen-units=16",
    "--config",
    "profile.dist.package.baylee-client-core.codegen-units=16",
    "--config",
    "profile.dist.package.baylee-client-kit.codegen-units=16",
];

/// The release client without a profile and with the debug key, in a target
/// directory that is kept, for trying a change on an emulator.
pub(super) fn trial(args: &Options, root: &Path, destination: &Path) -> Result<i32> {
    preflight(None)?;
    if args.check {
        eprintln!("a trial build is ready");
        return Ok(0);
    }
    let (triple, library) = Platform::Android.target();
    let target = root.join("target/mobile-trial");
    let status = Platform::Android
        .cargo(Kind::Trial)?
        .args(["--profile", "dist", "--target", triple])
        .args(QUICK)
        .arg("--target-dir")
        .arg(&target)
        .status()?;
    ensure!(status.success(), "building the trial client failed");
    let work = tempfile::Builder::new()
        .prefix(".trial-")
        .tempdir_in(destination)?;
    let place = destination.join(format!("trial-{}.apk", crate::secret::hex(4)?));
    let binary = target.join(triple).join("dist").join(library);
    args.package(&binary, &work.path().join("app"), &place, Kind::Trial)?;
    println!("{}", place.display());
    Ok(0)
}

/// Pin a stable toolchain. Choosing the newest installed preview implicitly
/// would change release inputs whenever Android Studio updated itself.
struct Sdk {
    environment: Vec<(String, String)>,
    tools: PathBuf,
    platform: PathBuf,
    llvm: PathBuf,
    java: PathBuf,
    keytool: PathBuf,
    apksigner: PathBuf,
}

impl Sdk {
    fn load() -> Result<Self> {
        let environment = crate::mobile::android_env_for(MIN_API)?;
        let path = |key| {
            environment
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| PathBuf::from(v))
                .with_context(|| format!("missing {key}"))
        };
        let sdk = path("ANDROID_HOME")?;
        let ar = path("AR_aarch64_linux_android")?;
        let llvm = ar
            .parent()
            .and_then(Path::parent)
            .context("invalid NDK tools path")?;
        let tools = sdk.join("build-tools/35.0.0");
        let platform = sdk.join(format!("platforms/android-{TARGET_API}/android.jar"));
        ensure!(
            tools.is_dir() && platform.is_file(),
            "install Android SDK Build Tools 35.0.0 and Platform {TARGET_API}"
        );
        let apksigner = std::path::absolute(tools.join("lib/apksigner.jar"))?;
        ensure!(apksigner.is_file(), "missing {}", apksigner.display());
        Ok(Self {
            java: java_tool("java", &environment)?,
            keytool: java_tool("keytool", &environment)?,
            apksigner,
            environment,
            tools,
            platform,
            llvm: llvm.to_owned(),
        })
    }

    /// Keep credentials out of the tools and the long-lived adb daemon.
    /// Only the signer receives the two password variables, explicitly.
    fn command(&self, program: impl AsRef<Path>) -> Command {
        let mut command = Command::new(program.as_ref());
        command
            .env_clear()
            .envs(self.environment.iter().map(|(k, v)| (k, v)));
        for key in [
            "HOME",
            "USERPROFILE",
            "LANG",
            "LC_CTYPE",
            "SystemRoot",
            "TMP",
            "TEMP",
            "TMPDIR",
            "ANDROID_USER_HOME",
        ] {
            if let Some(value) = env::var_os(key) {
                command.env(key, value);
            }
        }
        command
    }

    fn tool(&self, name: &str) -> Command {
        self.command(self.tools.join(name))
    }
}

/// The absolute path of a program that is given the key's password: `JAVA_HOME`'s
/// own, or without one the first on `PATH`.
fn java_tool(name: &str, environment: &[(String, String)]) -> Result<PathBuf> {
    let value = |key| environment.iter().find(|(k, _)| k == key).map(|(_, v)| v);
    let dirs = match value("JAVA_HOME") {
        Some(home) => vec![Path::new(home).join("bin")],
        None => value("PATH").map_or_default(|path| env::split_paths(path).collect()),
    };
    let file = format!("{name}{}", env::consts::EXE_SUFFIX);
    let found = dirs.iter().map(|dir| dir.join(&file)).find(|p| p.is_file());
    let found = found.with_context(|| format!("no {name}: install JDK 17 and set JAVA_HOME"))?;
    Ok(std::path::absolute(found)?)
}

fn checked(command: &mut Command) -> Result<String> {
    let result = command
        .output()
        .with_context(|| format!("running {}", command.get_program().display()))?;
    let tool = command.get_program().to_string_lossy();
    ensure!(
        result.status.success(),
        "{tool} exited with {}: {}",
        result.status,
        crate::run::text(&result).trim()
    );
    Ok(String::from_utf8(result.stdout)?)
}

fn assemble(sdk: &Sdk, input: &Package<'_>, id: &str) -> Result<PathBuf> {
    let work = input.work;
    let compiled = work.join("res.zip");
    checked(
        sdk.tool("aapt2")
            .args(["compile", "--dir"])
            .arg(ICONS)
            .arg("-o")
            .arg(&compiled),
    )?;

    let assets = work.join("assets");
    super::resources(&assets)?;
    let xml = work.join("AndroidManifest.xml");
    fs::write(
        &xml,
        manifest(id, input.build, input.kind == Kind::Training),
    )?;
    let apk = work.join("unsigned.apk");
    checked(
        sdk.tool("aapt2")
            .arg("link")
            .arg("-I")
            .arg(&sdk.platform)
            .arg("--manifest")
            .arg(xml)
            .arg("-A")
            .arg(assets)
            .arg("-o")
            .arg(&apk)
            .arg(compiled),
    )?;

    // Add only the verified libraries. Compressed, though Android would map
    // them straight from the package: nobody but the player's browser
    // carries this file, and the client is 510 MB plain and 145 MB packed.
    // The JDK is already needed by apksigner.
    let libs = native::stage(sdk, input)?;
    checked(
        sdk.command("jar")
            .args(["--update", "--no-manifest", "--file"])
            .arg(&apk)
            .arg("-C")
            .arg(work)
            .arg(libs),
    )?;
    let aligned = work.join("aligned.apk");
    checked(
        sdk.tool("zipalign")
            .args(["-P", "16", "4"])
            .arg(apk)
            .arg(&aligned),
    )?;
    Ok(aligned)
}

fn manifest(id: &str, build: u32, training: bool) -> String {
    // The package of a later, finished version keeps the id and drops the word.
    let label = if training {
        "Baylee PGO"
    } else {
        "Baylee Test"
    };
    // The training duel is self-contained and requires no network access.
    let internet = if training {
        ""
    } else {
        r#"<uses-permission android:name="android.permission.INTERNET" />"#
    };
    let version = env!("CARGO_PKG_VERSION");
    format!(
        r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="{id}" android:versionCode="{build}" android:versionName="{version}">
    <uses-sdk android:minSdkVersion="{MIN_API}" android:targetSdkVersion="{TARGET_API}" />
    {internet}
    <application android:label="{label}" android:icon="@mipmap/launcher"
        android:hasCode="false" android:extractNativeLibs="true"
        android:allowBackup="false" android:usesCleartextTraffic="false"
        android:testOnly="{training}" android:debuggable="{training}">
        <activity android:name="{ACTIVITY}" android:exported="true"
            android:screenOrientation="sensorLandscape"
            android:configChanges="orientation|keyboardHidden|screenSize|smallestScreenSize|screenLayout|density">
            <meta-data android:name="android.app.lib_name" android:value="baylee_client_android" />
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `--send` and `--sign` both ask before anything leaves or a key
    /// is used.
    #[test]
    fn only_the_package_its_record_describes_is_sent_or_signed() {
        let dir = tempfile::tempdir().unwrap();
        let sha = "a".repeat(40);
        let look = || prepared(&sha, dir.path()).map(|(apk, _)| apk);
        assert!(look().unwrap_err().to_string().contains("nothing built"));
        let place = dir.path().join(&sha).join(PREPARED);
        fs::create_dir_all(&place).unwrap();
        let apk = place.join(UNSIGNED);
        fs::write(&apk, "built").unwrap();
        let describe = |commit: &str| {
            let record = serde_json::json!({
                "commit": commit, "sha256": output::digest(&apk).unwrap(),
            });
            output::write(&place.join(output::record_name("android", &sha)), &record).unwrap();
        };
        describe(&"b".repeat(40));
        assert!(look().is_err(), "another commit's");
        describe(&sha);
        assert_eq!(look().unwrap(), apk);
        fs::write(&apk, "changed").unwrap();
        assert!(look().is_err(), "another file");
    }

    #[test]
    fn only_a_training_apk_can_be_debugged() {
        let release = manifest(RELEASE_ID, 402, false);
        assert!(release.contains(r#"package="app.baylee.client" android:versionCode="402""#));
        assert!(release.contains(env!("CARGO_PKG_VERSION")));
        assert!(release.contains("android.permission.INTERNET"));
        assert!(release.contains(r#"android:label="Baylee Test" android:icon="@mipmap/launcher""#));
        assert!(release.contains(r#"android:debuggable="false""#));
        assert!(release.contains(r#"android:testOnly="false""#));
        assert!(release.contains(r#"android:allowBackup="false""#));
        assert!(release.contains(r#"android:usesCleartextTraffic="false""#));
        assert!(release.contains(r#"android:extractNativeLibs="true""#));
        assert!(release.contains(r#"android:value="baylee_client_android""#));
        let train = manifest("app.baylee.client.pgo.runabc", 402, true);
        assert!(!train.contains("android.permission.INTERNET"));
        assert!(train.contains(r#"android:debuggable="true""#));
        assert!(train.contains(r#"android:testOnly="true""#));
    }
}
