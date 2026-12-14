//! Build a `NativeActivity` APK from exactly the library compiled with the
//! chosen PGO flags. The LAN/dev-control manifest belongs to cargo-apk.

mod native;
mod signing;
mod training;

use super::Package;
use anyhow::{Context, Result, ensure};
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

pub(super) fn preflight(device: &str, interactive: bool) -> Result<()> {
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
    signing::preflight(&sdk, interactive)?;
    training::preflight(&sdk, device)
}

pub(super) fn package(input: &Package<'_>, interactive: bool) -> Result<()> {
    ensure!(
        input.build > 0 && i32::try_from(input.build).is_ok(),
        "Android versionCode must be a positive signed 32-bit integer"
    );
    ensure!(!input.output.try_exists()?, "Android output already exists");
    let sdk = Sdk::load()?;
    let id = if input.training {
        format!("{RELEASE_ID}.pgo.run{}", crate::secret::hex(12)?)
    } else {
        RELEASE_ID.to_owned()
    };
    let aligned = assemble(&sdk, input, &id)?;
    let signed = input.work.join("signed.apk");
    signing::sign(&sdk, &aligned, &signed, input.training, interactive)?;
    checked(
        sdk.tool("zipalign")
            .args(["-c", "-P", "16", "4"])
            .arg(&signed),
    )?;
    let artifact = if input.training {
        training::collect(&sdk, input, &id, &signed)?
    } else {
        signed
    };
    // Work and output share a filesystem. An atomic link refuses to replace
    // another run's output even if it appeared during a long training run.
    fs::hard_link(artifact, input.output).context("publishing Android output")
}

/// Pin a stable toolchain. Choosing the newest installed preview implicitly
/// would change release inputs whenever Android Studio updated itself.
struct Sdk {
    environment: Vec<(String, String)>,
    tools: PathBuf,
    platform: PathBuf,
    llvm: PathBuf,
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
        Ok(Self {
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
    let resources = work.join("res");
    let icon_dir = resources.join("mipmap-xxxhdpi");
    fs::create_dir_all(&icon_dir)?;
    fs::copy(
        "crates/baylee-client/assets/brand/apple-touch-icon.png",
        icon_dir.join("launcher.png"),
    )?;
    let compiled = work.join("res.zip");
    checked(
        sdk.tool("aapt2")
            .args(["compile", "--dir"])
            .arg(resources)
            .arg("-o")
            .arg(&compiled),
    )?;

    let assets = work.join("assets");
    super::resources(&assets)?;
    let xml = work.join("AndroidManifest.xml");
    fs::write(&xml, manifest(id, input.build, input.training))?;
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

    // Add only the verified libraries, stored uncompressed so the native
    // loader can mmap them directly. The JDK is already needed by apksigner.
    let libs = native::stage(sdk, input)?;
    checked(
        sdk.command("jar")
            .args(["--update", "--no-compress", "--no-manifest", "--file"])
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
    let label = if training { "Baylee PGO" } else { "Baylee" };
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
        android:hasCode="false" android:extractNativeLibs="false"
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

    #[test]
    fn only_a_training_apk_can_be_debugged() {
        let release = manifest(RELEASE_ID, 402, false);
        assert!(release.contains(r#"package="app.baylee.client" android:versionCode="402""#));
        assert!(release.contains(env!("CARGO_PKG_VERSION")));
        assert!(release.contains("android.permission.INTERNET"));
        assert!(release.contains(r#"android:debuggable="false""#));
        assert!(release.contains(r#"android:testOnly="false""#));
        assert!(release.contains(r#"android:allowBackup="false""#));
        assert!(release.contains(r#"android:usesCleartextTraffic="false""#));
        assert!(release.contains(r#"android:extractNativeLibs="false""#));
        assert!(release.contains(r#"android:value="baylee_client_android""#));
        let train = manifest("app.baylee.client.pgo.runabc", 402, true);
        assert!(!train.contains("android.permission.INTERNET"));
        assert!(train.contains(r#"android:debuggable="true""#));
        assert!(train.contains(r#"android:testOnly="true""#));
    }
}
