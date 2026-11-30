//! Pass the original compile outputs between jobs in one release run.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{env, fs, path::Path};

const PROGRAMS: [&str; 4] = [
    "baylee-client",
    "baylee-launch",
    "baylee-seat",
    "baylee-engine-local",
];
const SYMBOLS: &str = "baylee-client.dSYM";
const IDENTITY: &str = "mac-build.json";
const ARCHIVE: &str = "target/mac-binaries.tar.gz";

#[derive(PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Build {
    target: String,
    commit: String,
    run: String,
}

impl Build {
    fn current(target: &str) -> Result<Self> {
        ensure!(
            matches!(target, "aarch64-apple-darwin" | "x86_64-apple-darwin"),
            "invalid Mac build target"
        );
        Ok(Self {
            target: target.to_owned(),
            commit: env::var("GITHUB_SHA")?,
            run: env::var("GITHUB_RUN_ID")?,
        })
    }
}

pub(super) fn pack(root: &Path, target: &str) -> Result<()> {
    let build = Build::current(target)?;
    let bin = super::engine::dist(root, target);
    let gzip = flate2::write::GzEncoder::new(
        fs::File::create(root.join(ARCHIVE))?,
        flate2::Compression::default(),
    );
    let mut tar = tar::Builder::new(gzip);
    for program in PROGRAMS {
        tar.append_path_with_name(bin.join(program), program)
            .with_context(|| format!("packing {program}"))?;
    }
    if bin.join(SYMBOLS).is_dir() {
        tar.append_dir_all(SYMBOLS, fs::canonicalize(bin.join(SYMBOLS))?)?;
    }
    let identity = serde_json::to_vec(&(build, env::var(super::engine::KEY)?))?;
    let mut header = tar::Header::new_gnu();
    header.set_mode(0o644);
    header.set_size(identity.len() as u64);
    header.set_cksum();
    tar.append_data(&mut header, IDENTITY, identity.as_slice())?;
    tar.into_inner()?.finish()?;
    Ok(())
}

pub(super) fn stage(root: &Path, target: &str, archive: &Path) -> Result<()> {
    let expected = Build::current(target)?;
    let bin = super::engine::dist(root, target);
    ensure!(!bin.exists(), "the Mac dist directory is already in use");
    let parent = bin.parent().context("missing Mac build directory")?;
    fs::create_dir_all(parent)?;
    let unwrapped = tempfile::tempdir_in(parent)?;
    let stage = unwrapped.path();
    baylee_update::archive::unpack(archive, baylee_update::archive::Format::TarGz, stage)?;
    let identity = fs::read(stage.join(IDENTITY))?;
    let (build, engine_key): (Build, String) = serde_json::from_slice(&identity)?;
    ensure!(
        build == expected,
        "the Mac binaries are from another build or target"
    );
    fs::remove_file(stage.join(IDENTITY))?;
    for program in PROGRAMS {
        ensure!(
            fs::symlink_metadata(stage.join(program))?.is_file(),
            "invalid binary {program}"
        );
    }
    fs::rename(stage, bin)?;
    super::engine::component_from_prepared(
        root,
        target,
        &root.join("target/engine-component"),
        &engine_key,
    )
}
