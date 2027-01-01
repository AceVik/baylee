//! Every APK of Baylee is put together here, from a library cargo built: the
//! release's, its training's, a trial's and the one `cargo dev android`
//! drives over the cable. They differ in their [`Manifest`] and their key.

#[cfg(any(all(test, unix), all(target_os = "macos", feature = "android-agent")))]
pub mod agent;
mod dex;
mod native;
mod signing;
mod training;

use super::{Kind, Options, Package, Platform, commit, output};
use crate::mobile::ANDROID_API as MIN_API;
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const RELEASE_ID: &str = "app.baylee.client";
const TARGET_API: &str = "35";
const ABI: &str = "arm64-v8a";
/// The class Android starts, and the only one in the package.
pub const ACTIVITY: &str = dex::CLASS;
/// What Android started up to 0.5.4. An icon on somebody's home screen names
/// it, and goes when no package has it any more, so it stays as another name.
const FIRST_ACTIVITY: &str = "android.app.NativeActivity";
/// What may change while the client runs: everything Android knows. It ends
/// and restarts the activity for a change that is not named here, and the
/// game with it: an evening's dark mode, another language, a second SIM card.
const CHANGES: &str = "colorMode|density|fontScale|fontWeightAdjustment|grammaticalGender|\
                       keyboard|keyboardHidden|layoutDirection|locale|mcc|mnc|navigation|\
                       orientation|screenLayout|screenSize|smallestScreenSize|touchscreen|uiMode";
/// Where Android looks for a package's classes.
const DEX: &str = "classes.dex";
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
    let manifest = Manifest {
        id: &id,
        build: input.build,
        purpose: match input.kind {
            Kind::Training => Purpose::Training,
            Kind::Release | Kind::Trial => Purpose::Play,
        },
    };
    let aligned = assemble(&sdk, input.work, input.binary, &manifest)?;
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

/// The APK `cargo dev android` installs, of `binary`, as `apk`: signed with
/// the SDK's debug key, readable over the cable, allowed to dial a gateway
/// without a certificate and started with `environment`.
pub fn development(
    id: &str,
    binary: &Path,
    environment: &[(String, String)],
    apk: &Path,
) -> Result<()> {
    let id = own_id(id)?;
    let sdk = Sdk::load()?;
    signing::preflight_debug(&sdk)?;
    let folder = apk.parent().context("no folder for the APK")?;
    fs::create_dir_all(folder)?;
    let work = tempfile::Builder::new()
        .prefix(".apk-")
        .tempdir_in(folder)?;
    let manifest = Manifest {
        id,
        build: super::build_number()?,
        purpose: Purpose::Development,
    };
    if !environment.is_empty() {
        let libs = work.path().join("lib").join(ABI);
        fs::create_dir_all(&libs)?;
        fs::write(libs.join("wrap.sh"), wrapper(environment)?)?;
    }
    let aligned = assemble(&sdk, work.path(), binary, &manifest)?;
    let signed = work.path().join("signed.apk");
    signing::sign(&sdk, &aligned, &signed, true, None)?;
    check_alignment(&sdk, &signed)?;
    fs::rename(signed, apk).context("publishing the development APK")
}

/// What starts the process of a debuggable app instead of Android itself: the
/// one way an app gets an environment.
fn wrapper(environment: &[(String, String)]) -> Result<String> {
    use std::fmt::Write as _;
    let mut script = String::from("#!/system/bin/sh\n");
    for (name, value) in environment {
        ensure!(
            name.starts_with(|c: char| c.is_ascii_alphabetic())
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
            "{name:?} is no name for an environment variable"
        );
        ensure!(
            !value.contains(['\'', '\n', '\0']),
            "the value of {name} cannot be quoted"
        );
        writeln!(script, "export {name}='{value}'")?;
    }
    script.push_str("exec \"$@\"\n");
    Ok(script)
}

/// Android's rule for an application id: two or more names of letters,
/// digits and `_`, each beginning with a letter.
/// The id of a development client, which stands beside the player's and never
/// in its place.
fn own_id(id: &str) -> Result<&str> {
    ensure!(
        valid_id(id) && id != RELEASE_ID,
        "a development client needs an application id of its own, not {id:?}"
    );
    Ok(id)
}

fn valid_id(id: &str) -> bool {
    id.contains('.')
        && id.split('.').all(|name| {
            name.starts_with(|c: char| c.is_ascii_alphabetic())
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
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

fn assemble(sdk: &Sdk, work: &Path, binary: &Path, app: &Manifest<'_>) -> Result<PathBuf> {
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
    fs::write(&xml, app.to_string())?;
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

    // Add only the one class and the verified libraries. Compressed, though Android would map
    // them straight from the package: nobody but the player's browser
    // carries this file, and the client is 510 MB plain and 145 MB packed.
    // The JDK is already needed by apksigner.
    fs::write(work.join(DEX), dex::classes())?;
    let libs = native::stage(sdk, work, binary)?;
    checked(
        sdk.command("jar")
            .args(["--update", "--no-manifest", "--file"])
            .arg(&apk)
            .arg("-C")
            .arg(work)
            .arg(DEX)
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

/// What an APK is for, which its manifest follows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Purpose {
    /// The player's: the release and a trial of it.
    Play,
    /// The profile's training, which needs nobody and reaches nothing.
    Training,
    /// A developer's, driven over the cable (`cargo dev android`).
    Development,
}

/// What Android is told about the package.
struct Manifest<'a> {
    id: &'a str,
    build: u32,
    purpose: Purpose,
}

impl std::fmt::Display for Manifest<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { id, build, purpose } = self;
        // The package of a later, finished version keeps the id and drops the word.
        let label = match purpose {
            Purpose::Play => "Baylee Test",
            Purpose::Training => "Baylee PGO",
            Purpose::Development => "Baylee Dev",
        };
        let training = *purpose == Purpose::Training;
        let development = *purpose == Purpose::Development;
        // `run-as` reads the profile and the harness's pictures out of the
        // app's own folder, and that takes a debuggable package.
        let debuggable = training || development;
        let version = env!("CARGO_PKG_VERSION");
        // The training duel is self-contained and requires no network access,
        // and no link should meet it.
        let internet = if training {
            ""
        } else {
            r#"<uses-permission android:name="android.permission.INTERNET" />
    <uses-permission android:name="android.permission.RECORD_AUDIO" />
    <uses-feature android:name="android.hardware.microphone" android:required="false" />
    <uses-permission android:name="android.permission.USE_BIOMETRIC" />"#
        };
        let links = if training {
            ""
        } else {
            r#"<intent-filter>
                <action android:name="android.intent.action.VIEW" />
                <category android:name="android.intent.category.DEFAULT" />
                <category android:name="android.intent.category.BROWSABLE" />
                <data android:scheme="baylee" />
            </intent-filter>"#
        };
        // `singleTask`: a link reaches the client that runs. A second activity
        // would enter `android_main` again in the same process, which has its
        // event loop already.
        write!(
            f,
            r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="{id}" android:versionCode="{build}" android:versionName="{version}">
    <uses-sdk android:minSdkVersion="{MIN_API}" android:targetSdkVersion="{TARGET_API}" />
    {internet}
    <application android:label="{label}" android:icon="@mipmap/launcher"
        android:hasCode="true" android:extractNativeLibs="true"
        android:allowBackup="false" android:usesCleartextTraffic="{development}"
        android:testOnly="{training}" android:debuggable="{debuggable}">
        <activity android:name="{ACTIVITY}" android:exported="true"
            android:launchMode="singleTask"
            android:screenOrientation="sensorLandscape"
            android:configChanges="{CHANGES}">
            <meta-data android:name="android.app.lib_name" android:value="baylee_client_android" />
            {links}
        </activity>
        <activity-alias android:name="{FIRST_ACTIVITY}" android:exported="true"
            android:targetActivity="{ACTIVITY}">
            <meta-data android:name="android.app.lib_name" android:value="baylee_client_android" />
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity-alias>
    </application>
</manifest>"#
        )
    }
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

    fn manifest(id: &str, purpose: Purpose) -> String {
        Manifest {
            id,
            build: 402,
            purpose,
        }
        .to_string()
    }

    /// What a player installs can be neither read over the cable nor sent
    /// over an open line; what a developer drives is told apart by its id.
    #[test]
    fn a_players_apk_cannot_be_debugged() {
        let release = manifest(RELEASE_ID, Purpose::Play);
        assert!(release.contains(r#"package="app.baylee.client" android:versionCode="402""#));
        assert!(release.contains(env!("CARGO_PKG_VERSION")));
        assert!(release.contains("android.permission.INTERNET"));
        assert!(release.contains("android.permission.RECORD_AUDIO"));
        assert!(release.contains(r#"android:label="Baylee Test" android:icon="@mipmap/launcher""#));
        assert!(release.contains(r#"android:debuggable="false""#));
        assert!(release.contains(r#"android:testOnly="false""#));
        assert!(release.contains(r#"android:allowBackup="false""#));
        assert!(release.contains(r#"android:usesCleartextTraffic="false""#));
        assert!(release.contains(r#"android:extractNativeLibs="true""#));
        let train = manifest("app.baylee.client.pgo.runabc", Purpose::Training);
        assert!(!train.contains("android.permission.INTERNET"));
        assert!(!train.contains("android.permission.RECORD_AUDIO"));
        assert!(train.contains(r#"android:debuggable="true""#));
        assert!(train.contains(r#"android:testOnly="true""#));
        assert!(train.contains(r#"android:usesCleartextTraffic="false""#));
        let develop = manifest("local.baylee.client", Purpose::Development);
        assert!(develop.contains(r#"android:debuggable="true""#));
        assert!(develop.contains(r#"android:testOnly="false""#));
        assert!(develop.contains(r#"android:usesCleartextTraffic="true""#));
    }

    /// The class in the package is what starts, it takes the website's links
    /// into the client that runs, and an icon placed before 0.6.0 still names
    /// something that starts it.
    #[test]
    fn the_icon_and_a_link_both_start_the_one_activity() {
        for purpose in [Purpose::Play, Purpose::Development, Purpose::Training] {
            let xml = manifest("a.b", purpose);
            assert!(xml.contains(r#"android:allowBackup="false""#));
            assert_eq!(
                xml.contains("android.permission.USE_BIOMETRIC"),
                purpose != Purpose::Training
            );
            let (activity, alias) = xml.split_once("<activity-alias").expect("both");
            assert!(
                activity.contains(r#"<activity android:name="app.baylee.client.BayleeActivity""#)
            );
            assert!(activity.contains(r#"android:launchMode="singleTask""#));
            assert!(!activity.contains("category.LAUNCHER"), "one icon");
            assert_eq!(
                activity.contains(r#"<data android:scheme="baylee" />"#),
                purpose != Purpose::Training
            );
            assert!(alias.contains(r#"android:name="android.app.NativeActivity""#));
            assert!(alias.contains(r#"android:targetActivity="app.baylee.client.BayleeActivity""#));
            assert!(alias.contains("category.LAUNCHER"));
            // Android reads the library's name off whichever was started.
            for part in [activity, alias] {
                assert!(part.contains(r#"android:value="baylee_client_android""#));
            }
            assert!(xml.contains(r#"android:hasCode="true""#));
        }
    }

    #[test]
    fn a_development_client_never_takes_the_players_id() {
        for id in [
            "app.baylee.client",
            "baylee",
            "a..b",
            "1.b",
            "a.b c",
            "a.b\"",
            "",
        ] {
            assert!(own_id(id).is_err(), "{id:?}");
            // Before the SDK is looked for and anything is written.
            let nowhere = Path::new("none");
            let refused = development(id, nowhere, &[], nowhere).unwrap_err();
            assert!(refused.to_string().contains("of its own"), "{refused}");
        }
        for id in ["local.baylee.client", "local.baylee.lane_2"] {
            assert_eq!(own_id(id).unwrap(), id);
        }
    }

    #[test]
    fn a_development_clients_environment_stays_words() {
        let pair = |name: &str, value: &str| [(name.to_owned(), value.to_owned())];
        assert_eq!(
            wrapper(&pair("RUST_LOG", "a=b,$(c) \"d\"")).unwrap(),
            "#!/system/bin/sh\nexport RUST_LOG='a=b,$(c) \"d\"'\nexec \"$@\"\n"
        );
        for (name, value) in [("A B", ""), ("1", ""), ("", ""), ("A", "'"), ("A", "\n")] {
            assert!(wrapper(&pair(name, value)).is_err(), "{name:?} {value:?}");
        }
    }
}
