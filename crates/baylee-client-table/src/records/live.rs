//! The record of the game being played, on a disk.

use super::{FOLDER, file, past_header};
use baylee_client_core::bugreport::RecordFile;

/// The record of the game being played, on disk as it is played.
pub struct LiveRecord {
    /// Its file; `None` in a page, and in a process that has not opened the
    /// settings store (a test): both write nothing.
    path: Option<std::path::PathBuf>,
    /// The file, open for appending and locked, from the first step on.
    pub(super) file: Option<std::fs::File>,
    /// How many bytes of the record are on disk.
    written: usize,
    /// Whether the file holds the whole record, compacted: nothing more
    /// will be written.
    finished: bool,
}

impl LiveRecord {
    /// The kept record `name` (`bugreport::record_file_name`), in the
    /// settings store's records folder.
    pub fn new(name: &str) -> Self {
        Self::in_folder(crate::settings::store::folder(FOLDER), name)
    }

    /// The kept record `name` in `folder`; nothing is written without one.
    pub fn in_folder(folder: Option<std::path::PathBuf>, name: &str) -> Self {
        let path = folder
            .filter(|_| baylee_client_core::bugreport::is_record_file_name(name))
            .map(|folder| folder.join(name));
        Self {
            path,
            file: None,
            written: 0,
            finished: false,
        }
    }

    /// The kept record `name`, of which the first `written` bytes are on
    /// disk already: a game picked up again after a restart
    /// (`host::LocalHost::resume`) goes on in the file it was kept in.
    pub fn continuing(name: &str, written: usize) -> Self {
        Self::continuing_in(crate::settings::store::folder(FOLDER), name, written)
    }

    /// [`LiveRecord::continuing`] in `folder`.
    pub fn continuing_in(folder: Option<std::path::PathBuf>, name: &str, written: usize) -> Self {
        Self {
            written,
            ..Self::in_folder(folder, name)
        }
    }

    /// Appends what `record` gained since the last write, as one gzip
    /// member. Nothing until it is past its header: a game nobody played a
    /// step of is not worth a file.
    ///
    /// No `fsync` per step: a process that dies keeps what its `write`
    /// handed the system, and only a machine that loses power loses the
    /// last steps, which `finish` syncs.
    pub fn write(&mut self, record: &[u8]) {
        if self.finished || self.written >= record.len() || !past_header(record) {
            return;
        }
        self.append(&record[self.written..]);
    }

    /// Appends one verified piece received from the desktop worker.
    pub fn append(&mut self, bytes: &[u8]) -> bool {
        use std::io::Write as _;
        if self.finished || bytes.is_empty() {
            return false;
        }
        if self.file.is_none() {
            self.file = self.open();
        }
        let Some(file) = self.file.as_mut() else {
            return false;
        };
        if file
            .write_all(&baylee_client_core::bugreport::gzip(bytes))
            .is_err()
        {
            return false;
        }
        self.written += bytes.len();
        true
    }

    /// Compacts a successfully appended game on the supervisor thread.
    pub fn compact_kept(&mut self) {
        if self.file.take().is_none() {
            return;
        }
        let Some(record) = self
            .path
            .as_deref()
            .and_then(|p| file::read(p).ok())
            .and_then(|bytes| baylee_client_core::bugreport::inflate(&bytes))
        else {
            return;
        };
        if record.len() == self.written && record.ends_with(b"\n") {
            self.finish(&record);
        }
    }

    /// Writes the whole record as one member over the steps appended so far
    /// (atomically: a temporary renamed over it), and keeps nothing more.
    /// Called at the game's end and when the table is left.
    pub fn finish(&mut self, record: &[u8]) {
        if self.finished || !past_header(record) {
            return;
        }
        self.finished = true;
        // Unlocked and closed before the rename, which Windows refuses over
        // an open file.
        self.file = None;
        let Some(path) = self.path.as_ref() else {
            return;
        };
        crate::settings::store::write_at(path, baylee_client_core::bugreport::gzip(record));
        if let Some(folder) = path.parent() {
            retain(folder);
        }
    }

    /// The file, created for appending (its owner's alone, as every file
    /// the store writes), locked, and the folder trimmed to its bounds.
    fn open(&self) -> Option<std::fs::File> {
        let path = self.path.as_ref()?;
        let folder = path.parent()?;
        let _ = std::fs::create_dir_all(folder);
        let mut options = std::fs::OpenOptions::new();
        // Read as well: Windows locks only through a handle with read or
        // write access, and an append-only one has neither (no
        // `FILE_WRITE_DATA`), so `try_lock` failed there in silence and
        // another client's `recover` cut this game's record back while it
        // was being played (`what_a_crash_left_is_repaired_at_start`).
        options.read(true).append(true).create(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let file = options.open(path).ok()?;
        // Advisory, and only for `recover` in another client started while
        // this game is on: a file that cannot be locked is still written.
        let _ = file.try_lock();
        retain(folder);
        Some(file)
    }
}

/// Deletes the oldest records in `folder` past the bounds.
pub(super) fn retain(folder: &std::path::Path) {
    for doomed in baylee_client_core::bugreport::retention(&records_in(folder)) {
        let _ = std::fs::remove_file(folder.join(doomed));
    }
}

/// Every file in `folder`, with its size and when it was last written.
fn records_in(folder: &std::path::Path) -> Vec<RecordFile> {
    bevy::tasks::block_on(crate::files::Shelf::at(folder.to_owned()).list())
}

/// Repairs what a crash left of the kept records, once, at start.
pub fn recover() {
    if let Some(folder) = crate::settings::store::folder(FOLDER) {
        recover_in(&folder);
    }
}

/// [`recover`] in `folder`: each record cut short is cut back to its whole
/// lines, and one with nothing past its header removed. A whole file, and
/// one another client holds the lock on, is left as it is.
pub fn recover_in(folder: &std::path::Path) {
    use baylee_client_core::bugreport::{ReadBack, gzip, is_record_file_name, read_back};
    for RecordFile { name, .. } in records_in(folder) {
        if !is_record_file_name(&name) {
            continue;
        }
        let path = folder.join(&name);
        // Closed, and its lock given back, before anything is done to it.
        let bytes = {
            let Ok(mut open) = std::fs::File::open(&path) else {
                continue;
            };
            if let Err(std::fs::TryLockError::WouldBlock) = open.try_lock() {
                continue;
            }
            let Ok(bytes) = file::read_open(&mut open) else {
                continue;
            };
            bytes
        };
        match read_back(&bytes) {
            ReadBack::Whole | ReadBack::TooLarge => {}
            ReadBack::Torn(lines) => crate::settings::store::write_at(&path, gzip(&lines)),
            ReadBack::Empty => {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
}
