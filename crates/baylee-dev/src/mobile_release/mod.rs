//! Build twice from one clean commit. Only the instrumented client installed
//! on a selected device can produce the profile used for the signed package.
//!
//! On Android that takes half an hour and no key, so it ends in an unsigned
//! package beside its build record. `--send` hands it to the workflow that
//! signs it. `--sign` signs it here instead, with the owner's keystore, and
//! hands over the result.
mod android;
#[cfg(all(target_os = "macos", feature = "android-agent"))]
pub use android::agent::Follow;
pub use android::{ACTIVITY, development};
mod ios;
mod output;

use anyhow::{Context, Result, ensure};
use baylee_pgo::ClientPlan;
use clap::{Args, ValueEnum};
use std::{
    env,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a switch of the command line"
)]
#[derive(Args)]
pub struct Options {
    platform: Platform,
    /// Android adb serial or registered iPhone UDID to train on. Never choose the first device.
    #[arg(long, env = "BAYLEE_MOBILE_DEVICE", hide_env_values = true)]
    device: Option<String>,
    /// Private persistent directory outside the checkout
    /// [default: ~/.local/share/baylee/mobile-release].
    #[arg(long)]
    output: Option<PathBuf>,
    /// Verify what the chosen step needs (tools, device, key) and stop.
    #[arg(long)]
    check: bool,
    /// Android: send the unsigned package built from HEAD to the private draft, where
    /// `android.yml` signs it.
    #[arg(long, conflicts_with_all = ["sign", "trial"])]
    send: bool,
    /// Android: sign the package built from HEAD with the keystore on this machine and send
    /// it to the private draft.
    #[arg(long, conflicts_with = "trial")]
    sign: bool,
    /// Android: the release client without a profile, signed with the SDK's debug key, to try
    /// on an emulator. It has no build record and cannot be published.
    #[arg(long)]
    trial: bool,
}

/// What a package is for, which decides its identity, label and key.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// The instrumented client: a random id, the debug key, no network.
    Training,
    /// The release. Android leaves it unsigned for `--send` or `--sign`.
    Release,
    /// The release as it will look, signed with the debug key (Android).
    Trial,
}

#[derive(Clone, Copy, ValueEnum)]
enum Platform {
    Android,
    Ios,
}

struct Package<'a> {
    binary: &'a Path,
    work: &'a Path,
    output: &'a Path,
    kind: Kind,
    version: &'a str,
    build: u32,
    device: Option<&'a str>,
}

impl Platform {
    fn name(self) -> &'static str {
        match self {
            Self::Android => "android",
            Self::Ios => "ios",
        }
    }

    fn target(self) -> (&'static str, &'static str) {
        match self {
            Self::Android => ("aarch64-linux-android", "libbaylee_client_android.so"),
            Self::Ios => ("aarch64-apple-ios", "baylee-client"),
        }
    }

    fn cargo(self, kind: Kind) -> Result<Command> {
        let mut cargo = crate::run::cargo();
        // Keep operator inputs and repository credentials out of build scripts.
        for (key, _) in env::vars_os() {
            if let Some(name) = key.to_str()
                && (name.starts_with("BAYLEE_")
                    && !matches!(
                        name,
                        "BAYLEE_FEEDBACK_PUBLIC_URL" | "BAYLEE_REPORT_PUBLIC_URL"
                    )
                    || matches!(
                        name,
                        "GH_TOKEN"
                            | "GITHUB_TOKEN"
                            | "RUSTFLAGS"
                            | "CARGO_ENCODED_RUSTFLAGS"
                            | "RUSTC_WORKSPACE_WRAPPER"
                            | "CARGO_BUILD_TARGET_DIR"
                    )
                    || name.starts_with("CARGO_TARGET_") && name.ends_with("_RUSTFLAGS"))
            {
                cargo.env_remove(key);
            }
        }
        cargo
            .args(["build", "--locked"])
            .env("BAYLEE_GATEWAY", "https://gateway.baylee.app");
        if kind != Kind::Training {
            cargo.env("BAYLEE_RELEASE_BUILD", "1");
        }
        match self {
            Self::Android => {
                cargo
                    .args(["-p", "baylee-client-android", "--lib"])
                    .envs(crate::mobile::android_env_for(crate::mobile::ANDROID_API)?);
            }
            Self::Ios => {
                cargo
                    .args(["-p", "baylee-client", "--bin", "baylee-client"])
                    .env("IPHONEOS_DEPLOYMENT_TARGET", "16.0");
            }
        }
        Ok(cargo)
    }
}

impl Options {
    fn package(&self, binary: &Path, work: &Path, output: &Path, kind: Kind) -> Result<()> {
        fs::create_dir(work)?;
        let input = Package {
            binary,
            work,
            output,
            kind,
            version: VERSION.split_once('-').map_or(VERSION, |(base, _)| base),
            build: build_number()?,
            device: (kind == Kind::Training)
                .then_some(self.device.as_deref())
                .flatten(),
        };
        match self.platform {
            Platform::Android => android::package(&input),
            Platform::Ios => ios::package(&input),
        }
    }
}

/// The number Android and iOS compare when one build replaces another: this
/// version's, so a later version always installs over an earlier one.
fn build_number() -> Result<u32> {
    baylee_update::Version::parse(VERSION)
        .ok()
        .and_then(|version| baylee_update::version::build_number(&version))
        .with_context(|| format!("{VERSION} has no build number"))
}

/// Says what begins and how long after the start, for the next plan.
struct Clock(std::time::Instant);

impl Clock {
    fn start() -> Self {
        Self(std::time::Instant::now())
    }

    fn phase(&self, what: &str) {
        let seconds = self.0.elapsed().as_secs();
        eprintln!("[{:>3}:{:02}] {what}", seconds / 60, seconds % 60);
    }
}

fn commit() -> Result<String> {
    commit_by(|| {
        let mut git = Command::new("git");
        git.env_remove("BAYLEE_ANDROID_STORE_PASSWORD")
            .env_remove("BAYLEE_ANDROID_KEY_PASSWORD");
        git
    })
}

/// The commit of the current directory, whose release inputs are clean, asked
/// of the git that `git` prepares.
fn commit_by(git: impl Fn() -> Command) -> Result<String> {
    let git = |args: &[&str]| -> Result<String> {
        let result = git().args(args).output()?;
        ensure!(
            result.status.success(),
            "cannot verify the release checkout"
        );
        Ok(String::from_utf8(result.stdout)?.trim().to_owned())
    };
    ensure!(
        git(&[
            "status",
            "--porcelain",
            "--untracked-files=normal",
            "--",
            "crates",
            "art",
            "scripts/installers/android",
            "Cargo.toml",
            "Cargo.lock",
            ".cargo",
            "LICENSE",
            "NOTICE"
        ])?
        .is_empty(),
        "mobile release inputs must be clean"
    );
    let sha = git(&["rev-parse", "HEAD"])?;
    ensure!(
        sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
        "invalid Git commit"
    );
    Ok(sha)
}

pub fn run(args: &Options) -> Result<i32> {
    let android = matches!(args.platform, Platform::Android);
    ensure!(
        android || !(args.send || args.sign || args.trial),
        "--send, --sign and --trial are for Android only"
    );
    let root = env::current_dir()?;
    let destination = match &args.output {
        Some(output) => output.clone(),
        None => output::default_directory()?,
    };
    let destination = output::private_directory(&destination, &root)?;
    if args.send {
        return android::send(args, &destination);
    }
    if args.sign {
        return android::finish(args, &destination);
    }
    if args.trial {
        return android::trial(args, &root, &destination);
    }
    let device = args
        .device
        .as_deref()
        .filter(|device| !device.trim().is_empty())
        .context("specify a device")?;
    let profdata = baylee_pgo::profdata(OsStr::new("rustc"))?;
    if android {
        android::preflight(Some(device))?;
    } else {
        ios::preflight(device)?;
    }
    if args.check {
        eprintln!("{} build and training are ready", args.platform.name());
        return Ok(0);
    }
    build(args, root, profdata, &destination)
}

/// Both builds with the training between them, and the package.
fn build(args: &Options, root: PathBuf, profdata: PathBuf, destination: &Path) -> Result<i32> {
    let android = matches!(args.platform, Platform::Android);
    let sha = commit()?;
    let clock = Clock::start();
    let (triple, binary) = args.platform.target();
    let scratch = tempfile::Builder::new()
        .prefix(".training-")
        .tempdir_in(destination)?;
    let dir = scratch.path();
    let plan = ClientPlan {
        root,
        profdata,
        cargo: PathBuf::from("cargo"),
        wrapper: env::current_exe()?,
        targets: dir.into(),
        work: dir.into(),
        profile: "dist".into(),
        triple: triple.into(),
    };
    let raw = dir.join("baylee.profraw");
    {
        let train = tempfile::tempdir_in(dir)?;
        let target = train.path().join("target");
        clock.phase(&format!("building the instrumented {triple} at {sha}"));
        plan.instrument_mobile(&mut args.platform.cargo(Kind::Training)?, &target)?;
        let exe = target.join(triple).join("dist").join(binary);
        clock.phase("packing it and training on the selected device");
        args.package(&exe, &train.path().join("app"), &raw, Kind::Training)?;
    }
    let merged = dir.join("merged.profdata");
    output::merge(&plan.profdata, &raw, &merged)?;
    ensure!(commit()? == sha, "checkout changed during training");
    clock.phase(&format!("building the profiled {triple}"));
    let build = plan.ship_mobile(
        &mut args.platform.cargo(Kind::Release)?,
        &dir.join("ship"),
        &merged,
    )?;
    let name = match args.platform {
        Platform::Android => android::UNSIGNED.to_owned(),
        Platform::Ios => format!("Baylee-{VERSION}-arm64.ipa"),
    };
    clock.phase("packing the release");
    let staged = tempfile::Builder::new()
        .prefix(".signed-")
        .tempdir_in(destination)?;
    let app = staged.path().join(name);
    args.package(
        &build.binaries.join(binary),
        &dir.join("package"),
        &app,
        Kind::Release,
    )?;
    ensure!(commit()? == sha, "checkout changed during packaging");
    let directory = match args.platform {
        Platform::Android => android::PREPARED,
        Platform::Ios => "ios",
    };
    output::record(args.platform, &sha, &app, &build)?;
    let final_dir = destination.join(&sha).join(directory);
    output::publish(staged, &final_dir)?;
    eprintln!(
        "Verified {} ({} functions, {} unmatched)",
        final_dir.display(),
        build.functions,
        build.unmatched
    );
    clock.phase("done");
    if android {
        eprintln!(
            "It is unsigned. This sends it to where android.yml signs it, from any directory, as \
             often as it takes:\n\n(cd '{}' && '{}' mobile-release android --send{})\n\n\
             The owner can sign it here instead, with --sign in the place of --send.",
            env::current_dir()?.display(),
            env::current_exe()?.display(),
            args.output
                .as_ref()
                .map_or_default(|output| format!(" --output '{}'", output.display()))
        );
    }
    Ok(0)
}

/// Files of the client's `assets` that no native client reads from disk, 24
/// MB of a package a phone has to download: the two stills are compiled into
/// the library (`vista::embed_stills`; only the browser fetches them by
/// name), the icons are other systems' or the masters others are rendered
/// from, and the rest no code names.
const NOT_FOR_A_PHONE: [&str; 10] = [
    "brand/apple-touch-icon.png",
    "brand/baylee-icon.png",
    "brand/baylee-window.png",
    "brand/baylee.icns",
    "brand/favicon-32.png",
    "scenes/baylee-guardian.png",
    "scenes/baylees-world.png",
    "scenes/sanctuary-frame.png",
    "scenes/tavern-lobby.png",
    "scenes/wayfinder-lantern.png",
];

fn resources(dir: &Path) -> Result<()> {
    copy_assets(Path::new("crates/baylee-client/assets"), dir, true)?;
    for file in NOT_FOR_A_PHONE {
        fs::remove_file(dir.join(file)).with_context(|| format!("leaving out {file}"))?;
    }
    for item in ["LICENSE", "NOTICE"] {
        fs::copy(item, dir.join(item))?;
    }
    Ok(())
}

fn copy_assets(source: &Path, dest: &Path, root: bool) -> Result<()> {
    fs::create_dir_all(dest)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name();
        if root && name == "world" {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_assets(&entry.path(), &dest.join(name), false)?;
        } else {
            ensure!(
                kind.is_file(),
                "invalid asset type: {}",
                entry.path().display()
            );
            fs::copy(entry.path(), dest.join(name))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a phone's package leaves out, no client code loads from disk: a
    /// name in quotes is a load, but for the browser's two stills, the
    /// developer's previews of a lineup and a guest book and the icons
    /// compiled in.
    #[test]
    fn nothing_a_phone_goes_without_is_loaded_by_name() {
        fn sources(dir: &Path, into: &mut Vec<PathBuf>) {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    sources(&path, into);
                } else if path.extension().is_some_and(|ext| ext == "rs") {
                    into.push(path);
                }
            }
        }
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for file in NOT_FOR_A_PHONE {
            let asset = crates.join("baylee-client/assets").join(file);
            assert!(asset.is_file(), "{file} is gone, and so is its reason");
        }
        let mut files = Vec::new();
        for name in ["", "-core", "-kit", "-table"] {
            sources(&crates.join(format!("baylee-client{name}/src")), &mut files);
        }
        assert!(files.len() > 300, "the client's sources");
        for path in files {
            let shown = ["vista/interior.rs", "lineup/ranked.rs", "devctl/seed.rs"];
            if shown.iter().any(|own| path.ends_with(own)) {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            for file in NOT_FOR_A_PHONE {
                assert!(
                    !text.contains(&format!("\"{file}\"")),
                    "{} loads {file}",
                    path.display()
                );
            }
        }
    }

    #[test]
    fn embedded_world_is_not_a_loose_asset() {
        let work = tempfile::tempdir().unwrap();
        let assets = work.path().join("assets");
        fs::create_dir_all(assets.join("nested/world")).unwrap();
        fs::write(assets.join("world"), b"embedded").unwrap();
        fs::write(assets.join("nested/world/keep"), b"keep").unwrap();
        let out = work.path().join("out");
        copy_assets(&assets, &out, true).unwrap();
        assert!(!out.join("world").exists());
        assert_eq!(fs::read(out.join("nested/world/keep")).unwrap(), b"keep");
    }
}
