//! A computer's and a phone's half: folders and files.
#![allow(clippy::unused_async)] // a page's half waits for its browser

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::Kept;
use crate::settings::{Refused, store};

fn said(error: &std::io::Error) -> Refused {
    Refused::Said(error.to_string())
}

pub(super) fn beside_settings(name: &str) -> Option<PathBuf> {
    store::folder(name)
}

pub(super) async fn list(folder: &Path) -> Vec<Kept> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let about = entry.metadata().ok().filter(std::fs::Metadata::is_file)?;
            let since = about.modified().ok();
            Some(Kept {
                name: entry.file_name().into_string().ok()?,
                bytes: about.len(),
                since_ms: since.map_or(0, epoch_ms),
            })
        })
        .collect()
}

/// `at` in milliseconds since the Unix epoch.
fn epoch_ms(at: SystemTime) -> u64 {
    at.duration_since(UNIX_EPOCH).map_or(0, |since| {
        u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
    })
}

pub(super) async fn read(folder: &Path, name: &str, most: usize) -> Option<Vec<u8>> {
    use std::io::Read as _;
    let file = std::fs::File::open(folder.join(name)).ok()?;
    let most = u64::try_from(most).ok()?;
    if file.metadata().ok()?.len() > most {
        return None;
    }
    let mut bytes = Vec::new();
    // The file may have grown since it was asked for its length.
    let read = file
        .take(most.saturating_add(1))
        .read_to_end(&mut bytes)
        .ok()?;
    (read as u64 <= most).then_some(bytes)
}

pub(super) async fn write(folder: &Path, name: &str, bytes: &[u8]) -> Result<(), Refused> {
    store::write_at_checked(&folder.join(name), bytes).map_err(|error| said(&error))
}

pub(super) async fn append(folder: &Path, name: &str, bytes: &[u8]) -> Result<(), Refused> {
    let add = || {
        std::fs::create_dir_all(folder)?;
        let mut options = std::fs::OpenOptions::new();
        options.append(true).create(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options.open(folder.join(name))?.write_all(bytes)
    };
    add().map_err(|error| said(&error))
}

pub(super) async fn remove(folder: &Path, name: &str) {
    let _ = std::fs::remove_file(folder.join(name));
}

pub(super) async fn hand_over(folder: &Path, name: &str, to: &Path) -> Result<(), Refused> {
    let hand = || {
        std::fs::create_dir_all(to)?;
        let from = folder.join(name);
        // Before the move, so that the file never stands in its new folder as
        // old as it is.
        std::fs::File::options()
            .append(true)
            .open(&from)?
            .set_modified(SystemTime::now())?;
        std::fs::rename(from, to.join(name))
    };
    hand().map_err(|error| said(&error))
}
