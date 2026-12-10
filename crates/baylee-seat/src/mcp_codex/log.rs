//! The controller's append-only log: what happened, never a token or a
//! prompt.

use super::stamp;
use std::{
    fs::OpenOptions,
    io::Write as _,
    path::{Path, PathBuf},
    time::SystemTime,
};

/// `<state_dir>/controller.log`.
pub(crate) struct Log {
    path: PathBuf,
}

impl Log {
    pub(crate) fn new(state_dir: &Path) -> Self {
        Self {
            path: state_dir.join("controller.log"),
        }
    }

    /// One UTC timestamped line. A log that cannot be written is not worth
    /// failing a game for.
    pub(crate) fn line(&self, message: &str) {
        let message = message.replace(['\n', '\r'], " ");
        let mut options = OpenOptions::new();
        options.create(true).append(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        if let Ok(mut file) = options.open(&self.path) {
            let _ = writeln!(file, "{} {message}", stamp::iso(SystemTime::now()));
        }
    }
}
