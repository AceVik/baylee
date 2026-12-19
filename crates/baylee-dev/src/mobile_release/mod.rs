//! Build twice from one clean commit. Only the instrumented client installed
//! on a selected device can produce the profile used for the signed package.
mod android;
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

#[derive(Args)]
pub struct Options {
    platform: Platform,
    /// Android adb serial or registered iPhone UDID. Never choose the first device.
    #[arg(long, env = "BAYLEE_MOBILE_DEVICE", hide_env_values = true)]
    device: String,
    /// Same positive build number on both platforms.
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=2_100_000_000))]
    build: u32,
    /// Private persistent directory outside the checkout.
    #[arg(long)]
    output: PathBuf,
    /// Verify the selected operator's signing setup without building or installing.
    #[arg(long)]
    check: bool,
    /// Ask for the Android password in apksigner at signing time (local TTY only).
    #[arg(long, conflicts_with = "check")]
    interactive: bool,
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
    training: bool,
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

    fn cargo(self, training: bool) -> Result<Command> {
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
        if !training {
            cargo.env("BAYLEE_RELEASE_BUILD", "1");
        }
        match self {
            Self::Android => {
                cargo
                    .args(["-p", "baylee-client-android", "--lib"])
                    .envs(crate::mobile::android_env_for("26")?);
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
    fn package(&self, binary: &Path, work: &Path, output: &Path, training: bool) -> Result<()> {
        fs::create_dir(work)?;
        let input = Package {
            binary,
            work,
            output,
            training,
            version: VERSION.split_once('-').map_or(VERSION, |(base, _)| base),
            build: self.build,
            device: training.then_some(&self.device),
        };
        match self.platform {
            Platform::Android => android::package(&input, self.interactive),
            Platform::Ios => ios::package(&input),
        }
    }
}

fn commit() -> Result<String> {
    let git = |args: &[&str]| -> Result<String> {
        let result = Command::new("git")
            .env_remove("BAYLEE_ANDROID_STORE_PASSWORD")
            .env_remove("BAYLEE_ANDROID_KEY_PASSWORD")
            .args(args)
            .output()?;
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
    ensure!(!args.device.trim().is_empty(), "specify a device");
    let profdata = baylee_pgo::profdata(OsStr::new("rustc"))?;
    match args.platform {
        Platform::Android => android::preflight(&args.device, args.interactive)?,
        Platform::Ios => {
            ensure!(!args.interactive, "--interactive is for Android only");
            ios::preflight(&args.device)?;
        }
    }
    let root = env::current_dir()?;
    let destination = output::private_directory(&args.output, &root)?;
    if args.check {
        eprintln!("{} signing configuration available", args.platform.name());
        return Ok(0);
    }
    let sha = commit()?;
    let (triple, binary) = args.platform.target();
    let scratch = tempfile::Builder::new()
        .prefix(".training-")
        .tempdir_in(&destination)?;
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
        warm: None,
    };
    let raw = dir.join("baylee.profraw");
    {
        let train = tempfile::tempdir_in(dir)?;
        let target = train.path().join("target");
        eprintln!("Building instrumented {triple} at {sha}");
        plan.instrument_mobile(&mut args.platform.cargo(true)?, &target)?;
        let exe = target.join(triple).join("dist").join(binary);
        eprintln!("Training on selected device");
        args.package(&exe, &train.path().join("app"), &raw, true)?;
    }
    let merged = dir.join("merged.profdata");
    output::merge(&plan.profdata, &raw, &merged)?;
    ensure!(commit()? == sha, "checkout changed during training");
    eprintln!("Building profiled {triple}");
    let build = plan.ship_mobile(&mut args.platform.cargo(false)?, &dir.join("ship"), &merged)?;
    let name = match args.platform {
        Platform::Android => format!("mobile-android-{sha}.apk"),
        Platform::Ios => format!("Baylee-{VERSION}-arm64.ipa"),
    };
    let staged = tempfile::Builder::new()
        .prefix(".signed-")
        .tempdir_in(&destination)?;
    let app = staged.path().join(name);
    args.package(
        &build.binaries.join(binary),
        &dir.join("package"),
        &app,
        false,
    )?;
    ensure!(commit()? == sha, "checkout changed during packaging");
    output::record(args, &sha, &app, &build)?;
    let final_dir = destination.join(&sha).join(args.platform.name());
    fs::create_dir_all(final_dir.parent().context("missing parent")?)?;
    ensure!(
        !final_dir.try_exists()?,
        "a signed build already exists in {}",
        final_dir.display()
    );
    fs::rename(staged.path(), &final_dir)?;
    eprintln!(
        "Verified {} ({} functions, {} unmatched)",
        final_dir.display(),
        build.functions,
        build.unmatched
    );
    Ok(0)
}

fn resources(dir: &Path) -> Result<()> {
    copy_assets(Path::new("crates/baylee-client/assets"), dir, true)?;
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
