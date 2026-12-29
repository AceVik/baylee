//! Private, opt-in Core ML artifacts. ORT's internal model key can depend
//! only on a file name. Give each verified graph, shape and runtime contract
//! a separate outer directory, even when replacing weights in place.

use crate::{HardwareConfig, selection::Device};
use anyhow::{Context as _, ensure};
use std::fs::{self, File};
use std::io::{ErrorKind, Read as _, Seek as _, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _};
use std::path::Path;

// PLATFORM(apple): Bind the device hint to Apple's hardware model identifier.
#[cfg(target_vendor = "apple")]
mod hint;
#[cfg(target_vendor = "apple")]
pub use hint::{read_coreml_hint, write_coreml_hint};

const ROOT: &str = "BAYLEE_COREML_CACHE_DIR";

fn namespace(root: &Path, key: &str, uid: u32) -> anyhow::Result<String> {
    ensure!(
        key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit()),
        "invalid Core ML cache digest"
    );
    check_root(root, uid)?;
    let system = rustix::system::uname();
    let release = system.release().to_str()?;
    ensure!(!release.contains('/'), "invalid OS release");
    Ok(format!(
        "{}-{}-{release}-ort{}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        ort::MINOR_VERSION,
    ))
}

pub(super) struct Cache {
    // A successful session publishes its generation name here. An empty file
    // after a failed or interrupted commit forces a fresh directory.
    current: File,
    generation: String,
    path: String,
}

impl Cache {
    pub(super) fn open(hw: &HardwareConfig) -> anyhow::Result<Option<Self>> {
        let root = std::env::var_os(ROOT);
        Self::acquire(hw, root.as_deref().map(Path::new))
    }

    fn acquire(hw: &HardwareConfig, root: Option<&Path>) -> anyhow::Result<Option<Self>> {
        let (Some(key), Some(root)) = (hw.coreml_cache_key.as_deref(), root) else {
            return Ok(None);
        };
        if root.as_os_str().is_empty() {
            return Ok(None);
        }
        let units = match hw.device {
            Some(Device::Npu) => "ane",
            Some(Device::Gpu) => "gpu",
            Some(Device::Accelerator) => "all",
            None => "default",
            Some(Device::Cpu) => anyhow::bail!("invalid Core ML device"),
        };
        let uid = rustix::process::geteuid().as_raw();
        let scope = namespace(root, key, uid)?;
        let slot = root.join(format!(
            "coreml-v1-{scope}-{units}-{}",
            key.to_ascii_lowercase()
        ));
        match fs::DirBuilder::new().mode(0o700).create(&slot) {
            Err(e) if e.kind() == ErrorKind::AlreadyExists => (),
            result => result?,
        }
        private_dir(&slot, uid)?;
        let mut current = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(
                (rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK)
                    .bits()
                    .cast_signed(),
            )
            .open(slot.join("current"))?;
        let meta = current.metadata()?;
        ensure!(
            meta.is_file()
                && meta.uid() == uid
                && meta.nlink() == 1
                && meta.mode() & 0o777 == 0o600,
            "unsafe Core ML cache marker"
        );
        current.try_lock().context("Core ML cache entry busy")?;
        let mut generation = String::new();
        (&current).take(33).read_to_string(&mut generation)?;
        if generation.is_empty() {
            let mut nonce = [0; 16];
            getrandom::fill(&mut nonce).map_err(|e| anyhow::anyhow!("Core ML cache nonce: {e}"))?;
            generation = format!("{:032x}", u128::from_ne_bytes(nonce));
            fs::DirBuilder::new()
                .mode(0o700)
                .create(slot.join(&generation))?;
        } else {
            ensure!(
                generation.len() == 32 && generation.bytes().all(|b| b.is_ascii_hexdigit()),
                "invalid Core ML cache marker"
            );
            check_artifacts(&slot.join(&generation), uid)?;
        }
        let path = slot.join(&generation);
        private_dir(&path, uid)?;
        let path = path
            .into_os_string()
            .into_string()
            .map_err(|_| anyhow::anyhow!("{ROOT} requires UTF-8"))?;
        // Even a hit can populate new subgraphs. Withdraw the marker before
        // handing ORT the directory and hold the lock through session commit.
        current.set_len(0)?;
        current.rewind()?;
        current.sync_all()?;
        Ok(Some(Self {
            current,
            generation,
            path,
        }))
    }

    pub(super) fn path(&self) -> &str {
        &self.path
    }

    pub(super) fn publish(mut self) -> anyhow::Result<()> {
        check_artifacts(Path::new(&self.path), rustix::process::geteuid().as_raw())?;
        self.current.write_all(self.generation.as_bytes())?;
        self.current.sync_all()?;
        Ok(())
    }
}

fn private_dir(path: &Path, uid: u32) -> anyhow::Result<()> {
    let m = path.symlink_metadata()?;
    ensure!(
        m.is_dir() && m.uid() == uid && m.mode() & 0o777 == 0o700,
        "{ROOT} requires private, user-owned directories (0700)"
    );
    Ok(())
}

fn check_root(root: &Path, uid: u32) -> anyhow::Result<()> {
    ensure!(
        root.is_absolute() && root.canonicalize()? == root,
        "{ROOT} must be absolute and canonical"
    );
    private_dir(root, uid)?;
    for path in root.ancestors().skip(1) {
        let m = path.symlink_metadata()?;
        // A sticky system temporary directory protects its user-owned entries.
        ensure!(
            m.is_dir()
                && (m.uid() == 0 || m.uid() == uid)
                && (m.mode() & 0o022 == 0 || m.mode() & 0o1000 != 0),
            "unsafe ancestor of {ROOT}"
        );
    }
    Ok(())
}

fn check_artifacts(path: &Path, uid: u32) -> anyhow::Result<()> {
    private_dir(path, uid)?;
    let mut pending = vec![path.to_owned()];
    let mut compiled = false;
    while let Some(dir) = pending.pop() {
        for item in dir.read_dir()? {
            let item = item?;
            let m = item.path().symlink_metadata()?;
            ensure!(
                m.uid() == uid && (m.is_dir() || (m.is_file() && m.nlink() == 1)),
                "unsafe Core ML cache artifact"
            );
            if m.is_dir() {
                if item.file_name() == "compiled_model.mlmodelc" {
                    ensure!(
                        item.path().read_dir()?.next().transpose()?.is_some(),
                        "empty compiled Core ML model"
                    );
                    compiled = true;
                }
                pending.push(item.path());
            }
        }
    }
    ensure!(compiled, "Core ML did not persist a compiled model");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt as _, symlink};
    use std::path::PathBuf;

    fn setup() -> anyhow::Result<(tempfile::TempDir, PathBuf, HardwareConfig)> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700))?;
        let hw = HardwareConfig {
            device: Some(Device::Npu),
            coreml_cache_key: Some("a".repeat(64)),
            ..HardwareConfig::default()
        };
        Ok((tmp, root, hw))
    }

    fn compiled(cache: &Cache) -> anyhow::Result<()> {
        let package = Path::new(cache.path()).join("part/model/compiled_model.mlmodelc");
        fs::create_dir_all(&package)?;
        fs::write(package.join("weights"), b"fixture")?;
        Ok(())
    }

    #[test]
    fn only_a_complete_unlocked_commit_is_reused() -> anyhow::Result<()> {
        let (_tmp, root, hw) = setup()?;
        let open = || Cache::acquire(&hw, Some(&root)).map(Option::unwrap);
        let partial = open()?;
        compiled(&partial)?;
        let abandoned = partial.path().to_owned();
        assert!(open().is_err());
        drop(partial);
        let committed = open()?;
        assert_ne!(committed.path(), abandoned);
        let path = committed.path().to_owned();
        compiled(&committed)?;
        committed.publish()?;
        let hit = open()?;
        assert_eq!(hit.path(), path);
        hit.publish()?;
        symlink(&root, Path::new(&path).join("nested-alias"))?;
        assert!(open().is_err());
        Ok(())
    }

    #[test]
    fn graph_and_compute_units_have_independent_directories() -> anyhow::Result<()> {
        let (_tmp, root, mut hw) = setup()?;
        let mut slots = std::collections::BTreeSet::new();
        for key in ["a".repeat(64), "b".repeat(64)] {
            hw.coreml_cache_key = Some(key);
            for device in [Device::Npu, Device::Gpu, Device::Accelerator] {
                hw.device = Some(device);
                let cache = Cache::acquire(&hw, Some(&root))?.unwrap();
                let slot = Path::new(cache.path()).parent().unwrap();
                assert!(slots.insert(slot.to_owned()));
                assert!(
                    cache.publish().is_err(),
                    "empty cache must not be published"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn cache_requires_opt_in_and_private_paths() -> anyhow::Result<()> {
        let (_tmp, root, mut hw) = setup()?;
        assert!(Cache::acquire(&hw, None)?.is_none());
        assert!(Cache::acquire(&hw, Some(Path::new("")))?.is_none());
        let alias = root.join("alias");
        symlink(&root, &alias)?;
        assert!(Cache::acquire(&hw, Some(&alias)).is_err());
        assert!(Cache::acquire(&hw, Some(Path::new("."))).is_err());
        fs::set_permissions(&root, fs::Permissions::from_mode(0o755))?;
        assert!(Cache::acquire(&hw, Some(&root)).is_err());
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700))?;
        hw.coreml_cache_key = Some("../".repeat(21) + "a");
        assert!(Cache::acquire(&hw, Some(&root)).is_err());
        hw.coreml_cache_key = None;
        assert!(Cache::acquire(&hw, Some(&alias))?.is_none());
        Ok(())
    }
}
