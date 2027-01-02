//! The chat's files (§10.2, §11.1): the sealed state file and one sealed,
//! length-prefixed history log per conversation, in the account's chat
//! folder `<config>/chat/<gw>/<tag>/`.
//!
//! The social machine reads through a [`ChatDisk`] when it restores and
//! writes by [`super::Effect`]s, which [`apply`] carries out on any
//! [`ChatDisk`]: the client routes its disk effects there without looking
//! inside them. Every record is sealed before it leaves the machine, so a
//! disk sees only ciphertext.

// PLATFORM(browser): a page keeps no file of an account, since whoever serves
// it could read them.
#[cfg(not(target_arch = "wasm32"))]
mod dir;
#[cfg(not(target_arch = "wasm32"))]
pub mod files;
pub mod names;

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use super::Effect;
#[cfg(not(target_arch = "wasm32"))]
pub use dir::DirDisk;

/// The state file's name, which is also its record's at-rest name.
pub const STATE_FILE: &str = "state.bin";

/// Who sat at the kept tables ([`super::Effect::SaveTables`]). This device's
/// alone: an account's archive is built from [`STATE_FILE`] and
/// [`HISTORY_DIR`] and refuses any other name.
pub const TABLES_FILE: &str = "tables.bin";

/// The messages of the game's inbox that do not open
/// ([`super::Effect::SaveUnopened`]). This device's alone, as they are
/// sealed for it: like [`TABLES_FILE`] no part of an archive.
pub const UNOPENED_FILE: &str = "unopened.bin";

/// What the name of a chat folder that could not be read goes on with, once it
/// is set aside.
pub const DAMAGED: &str = ".damaged-";

/// The folder history logs live in.
pub const HISTORY_DIR: &str = "history";

/// A history log's path from its at-rest name (`<h>.log`).
#[must_use]
pub fn history_path(name: &str) -> String {
    format!("{HISTORY_DIR}/{name}")
}

/// The chat folder of the account `tag` at `gateway`, relative to the
/// client's config directory: `chat/<gw>/<tag>`, where `<gw>` is the first
/// twelve hex characters of SHA-256 of the gateway's normalised base URL
/// (lower case, no trailing `/`); for the live gateway, of the address its
/// keys are bound to (`gateway_list::keyed`).
#[must_use]
pub fn chat_folder(gateway: &str, tag: &str) -> String {
    let normal = gateway.trim().trim_end_matches('/').to_ascii_lowercase();
    let normal = crate::lobby::gateway_list::keyed(&normal);
    let hash = Sha256::digest(normal.as_bytes());
    let gw = super::sealing::hex(&hash[..6]);
    let tag: String = tag.chars().filter(char::is_ascii_alphanumeric).collect();
    format!("chat/{gw}/{tag}")
}

/// Where the chat's files are kept: paths are relative to the account's
/// chat folder and use `/`.
pub trait ChatDisk {
    /// The whole file at `path`, if it is there.
    fn read(&self, path: &str) -> Option<Vec<u8>>;

    /// The names of the files in the folder `dir`, sorted; `""` selects the root.
    fn list(&self, dir: &str) -> Vec<String>;

    /// Replaces the file at `path` with `bytes` (temp file, then rename).
    ///
    /// # Errors
    ///
    /// A sentence when it can't be written.
    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), String>;

    /// Replaces a file that stays on this device, whatever becomes of the
    /// others: a disk that hands its files on leaves this one out and does
    /// not count it as a change.
    ///
    /// # Errors
    ///
    /// A sentence when it can't be written.
    fn keep(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        self.write(path, bytes)
    }

    /// Adds `bytes` to the end of the file at `path`, making it if needed.
    ///
    /// # Errors
    ///
    /// A sentence when it can't be written.
    fn append(&mut self, path: &str, bytes: &[u8]) -> Result<(), String>;

    /// Removes the file at `path`; a missing file is not an error.
    ///
    /// # Errors
    ///
    /// A sentence when it can't be removed.
    fn remove(&mut self, path: &str) -> Result<(), String>;

    /// Removes every file of the chat folder.
    ///
    /// # Errors
    ///
    /// A sentence when something can't be removed.
    fn remove_all(&mut self) -> Result<(), String>;
}

/// Carries out a disk effect ([`Effect::SaveState`], [`Effect::SaveTables`],
/// [`Effect::SaveUnopened`], [`Effect::AppendHistory`], [`Effect::RewriteHistory`],
/// [`Effect::DeleteAllLocal`]) on `disk`; `None` for any other effect.
pub fn apply(effect: &Effect, disk: &mut dyn ChatDisk) -> Option<Result<(), String>> {
    Some(match effect {
        Effect::SaveState(bytes) => disk.write(STATE_FILE, bytes),
        Effect::SaveTables(bytes) => disk.keep(TABLES_FILE, bytes),
        Effect::SaveUnopened(bytes) => disk.keep(UNOPENED_FILE, bytes),
        Effect::AppendHistory { file, record } => disk.append(file, record),
        Effect::RewriteHistory { file, bytes } if bytes.is_empty() => disk.remove(file),
        Effect::RewriteHistory { file, bytes } => disk.write(file, bytes),
        Effect::DeleteAllLocal => disk.remove_all(),
        _ => return None,
    })
}

/// A history log's frames: each record is `u32be(len) ‖ sealed`. A frame
/// whose length runs past the end is the end (a torn last write).
#[must_use]
pub fn frames(bytes: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut rest = bytes;
    while rest.len() >= 4 {
        let len = u32::from_be_bytes([rest[0], rest[1], rest[2], rest[3]]) as usize;
        let Some(frame) = rest.get(4..4 + len) else {
            break;
        };
        out.push(frame);
        rest = &rest[4 + len..];
    }
    out
}

/// One frame of a history log: `u32be(len) ‖ sealed`.
#[must_use]
pub fn frame(sealed: &[u8]) -> Vec<u8> {
    let len = u32::try_from(sealed.len()).unwrap_or(u32::MAX);
    let mut out = Vec::with_capacity(4 + sealed.len());
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(sealed);
    out
}

/// A disk in memory, for tests and the client's fake transport.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoryDisk {
    /// Every file, by path.
    pub files: BTreeMap<String, Vec<u8>>,
}

impl MemoryDisk {
    /// An empty disk.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl ChatDisk for MemoryDisk {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.files.get(path).cloned()
    }

    fn list(&self, dir: &str) -> Vec<String> {
        let prefix = if dir.is_empty() {
            String::new()
        } else {
            format!("{}/", dir.trim_end_matches('/'))
        };
        self.files
            .keys()
            .filter_map(|p| p.strip_prefix(&prefix))
            .filter(|rest| !rest.contains('/'))
            .map(str::to_string)
            .collect()
    }

    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        self.files.insert(path.to_string(), bytes.to_vec());
        Ok(())
    }

    fn append(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        self.files
            .entry(path.to_string())
            .or_default()
            .extend_from_slice(bytes);
        Ok(())
    }

    fn remove(&mut self, path: &str) -> Result<(), String> {
        self.files.remove(path);
        Ok(())
    }

    fn remove_all(&mut self) -> Result<(), String> {
        self.files.clear();
        Ok(())
    }
}
