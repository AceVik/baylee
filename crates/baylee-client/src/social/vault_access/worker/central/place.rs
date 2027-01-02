//! What this computer keeps of the account's chat: a folder of ciphertext that
//! one client at a time holds.
use super::{
    ChatDevice, Error,
    restore::{ensure_running, merge},
    sync::account_part,
};
use baylee_client_core::social::{
    self, Social,
    disk::{ChatDisk as _, DirDisk, MemoryDisk},
    vault::password::{ContextGuard, Scope},
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

mod repairs;
pub(super) const WAIT_ON_EXIT: bool = true;
pub(super) use repairs::Repairs;

/// The account's place on this computer, held for as long as this lives.
pub(super) struct Place {
    root: PathBuf,
    context: ContextGuard,
}

impl Place {
    #[allow(clippy::unused_async_trait_impl, clippy::unused_async)] // a page waits
    pub(super) async fn open(scope: Scope, cancelled: &AtomicBool) -> Result<Self, Error> {
        let root = crate::social::config_dir().ok_or(Error::Io)?;
        let context = wait_for_context(&root, scope, cancelled, Duration::from_secs(15))?;
        Ok(Self { root, context })
    }

    /// The place under `root`, as a test sets one up.
    #[cfg(test)]
    pub(super) fn at(root: &Path, scope: Scope) -> Result<Self, Error> {
        Ok(Self {
            root: root.to_owned(),
            context: ContextGuard::open(root, scope)?,
        })
    }

    pub(super) fn installation(&self) -> Result<String, Error> {
        self.context.installation()
    }

    /// Where `device`'s archive lies.
    pub(super) fn folder(&self, device: &ChatDevice) -> PathBuf {
        self.context
            .directory()
            .join(format!("central-{}.chat", device.device))
    }

    /// The account's own folder.
    #[allow(clippy::unnecessary_wraps)] // a page has none
    pub(super) fn own(&self) -> Option<&Path> {
        Some(self.context.directory())
    }

    pub(super) fn retire(&self) -> Result<(), Error> {
        self.context.retire()
    }

    /// Drops what older clients left for this account.
    pub(super) fn retire_imports(&self, origin: &str, tag: &str) {
        #[cfg(all(not(test), any(windows, target_os = "macos", target_os = "linux")))]
        self.context.retire_imports(&self.root, origin, tag);
        #[cfg(not(all(not(test), any(windows, target_os = "macos", target_os = "linux"))))]
        let _ = (&self.root, origin, tag);
    }
}

/// The archive's folder, in use.
pub(super) struct Local {
    pub(super) disk: DirDisk,
    folder: PathBuf,
}

impl Local {
    pub(super) fn at(folder: PathBuf) -> Self {
        Self {
            disk: DirDisk::new(&folder),
            folder,
        }
    }

    pub(super) fn snapshot(&self) -> Result<BTreeMap<String, Vec<u8>>, Error> {
        snapshot(&self.folder)
    }
}

fn wait_for_context(
    root: &Path,
    scope: Scope,
    cancelled: &AtomicBool,
    timeout: Duration,
) -> Result<ContextGuard, Error> {
    let deadline = Instant::now() + timeout;
    loop {
        ensure_running(cancelled)?;
        match ContextGuard::open(root, scope.clone()) {
            Err(Error::Busy) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(100));
            }
            result => return result,
        }
    }
}

pub(super) fn local_initial(
    device: &ChatDevice,
    paths: impl IntoIterator<Item = PathBuf>,
) -> Result<Option<MemoryDisk>, Error> {
    if device.history.is_some() {
        return Ok(None);
    }
    let keys = baylee_seal::DeviceSecrets::from_bytes(device.key.bytes());
    for path in paths {
        let archive = MemoryDisk {
            files: snapshot(&path)?,
        };
        if let Some(state) = archive.read(social::disk::STATE_FILE) {
            Social::validate_stored_state(&keys, &state).map_err(|_| Error::Authentication)?;
            return Ok(Some(archive));
        }
    }
    Ok(None)
}

fn persist(path: &Path, source: &MemoryDisk) -> Result<(), Error> {
    let before = snapshot(path)?;
    let mut target = social::disk::DirDisk::new(path);
    for (name, bytes) in &source.files {
        if name != social::disk::STATE_FILE {
            target.write(name, bytes).map_err(|_| Error::Io)?;
        }
    }
    if let Some(state) = source.files.get(social::disk::STATE_FILE) {
        target
            .write(social::disk::STATE_FILE, state)
            .map_err(|_| Error::Io)?;
    }
    for name in before
        .keys()
        .filter(|name| !source.files.contains_key(*name))
    {
        target.remove(name).map_err(|_| Error::Io)?;
    }
    Ok(())
}

pub(super) fn snapshot(folder: &Path) -> Result<BTreeMap<String, Vec<u8>>, Error> {
    let files = local_snapshot(folder)?;
    if !files.is_empty() && !files.contains_key(social::disk::STATE_FILE) {
        return Err(Error::Format);
    }
    Ok(files)
}

/// Startup needs to distinguish orphaned logs from filesystem errors. Never
/// publish this directly. Only the strict snapshot above may be uploaded.
pub(super) fn local_snapshot(folder: &Path) -> Result<BTreeMap<String, Vec<u8>>, Error> {
    check_directory(folder)?;
    check_directory(&folder.join(social::disk::HISTORY_DIR))?;
    let mut files = BTreeMap::new();
    let state = folder.join(social::disk::STATE_FILE);
    match std::fs::symlink_metadata(&state) {
        Ok(meta) if meta.is_file() => {
            files.insert(social::disk::STATE_FILE.into(), bounded_read(&state)?);
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        _ => return Err(Error::Io),
    }
    match std::fs::read_dir(folder.join(social::disk::HISTORY_DIR)) {
        Ok(entries) => {
            let mut total = files.values().map(Vec::len).sum::<usize>();
            for (at, entry) in entries.enumerate() {
                if at == social::MAX_CONVERSATIONS {
                    return Err(Error::Format);
                }
                let entry = entry.map_err(|_| Error::Io)?;
                if !entry.file_type().map_err(|_| Error::Io)?.is_file() {
                    return Err(Error::Io);
                }
                let name = entry.file_name().into_string().map_err(|_| Error::Format)?;
                if name.starts_with('.') {
                    continue;
                }
                let Some(stem) = name.strip_suffix(".log") else {
                    return Err(Error::Format);
                };
                if stem.len() != 16
                    || !stem
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
                {
                    return Err(Error::Format);
                }
                let bytes = bounded_read(&entry.path())?;
                total += bytes.len();
                if total > 256 * 1024 * 1024 {
                    return Err(Error::Format);
                }
                files.insert(social::disk::history_path(&name), bytes);
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err(Error::Io),
    }
    Ok(files)
}

fn check_directory(path: &Path) -> Result<(), Error> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) => {
            if !meta.is_dir() || meta.file_type().is_symlink() {
                return Err(Error::Io);
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt as _;
                if meta.file_attributes() & 0x400 != 0 {
                    return Err(Error::Io);
                }
            }
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(Error::Io),
    }
}

pub(in super::super) fn bounded_read(path: &std::path::Path) -> Result<Vec<u8>, Error> {
    use std::io::Read as _;
    let meta = std::fs::symlink_metadata(path).map_err(|_| Error::Io)?;
    if !meta.is_file() || meta.len() > 16 * 1024 * 1024 {
        return Err(Error::Format);
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(|_| Error::Io)?
        .take(16 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::Io)?;
    if bytes.len() > 16 * 1024 * 1024 {
        return Err(Error::Format);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests;
