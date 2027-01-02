//! The chat's files on a real file system.

use std::path::{Path, PathBuf};

use super::ChatDisk;

/// The chat folder on a real file system: the folder is made `0700` on
/// unix, a write goes through a temp file and a rename, and a path that
/// would leave the folder is refused.
#[derive(Clone, Debug)]
pub struct DirDisk {
    root: PathBuf,
}

impl DirDisk {
    /// The disk rooted at the account's chat folder.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn path(&self, path: &str) -> Result<PathBuf, String> {
        let fine = !path.is_empty()
            && path.split('/').all(|part| {
                !part.is_empty() && part != "." && part != ".." && !part.contains('\\')
            });
        if !fine {
            return Err("that is not a chat file's name".into());
        }
        Ok(path
            .split('/')
            .fold(self.root.clone(), |p, part| p.join(part)))
    }

    pub(super) fn make_dir(dir: &Path) -> Result<(), String> {
        let mut builder = std::fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt as _;
            builder.mode(0o700);
        }
        builder
            .create(dir)
            .map_err(|e| format!("the chat folder could not be made: {}", e.kind()))
    }
}

impl ChatDisk for DirDisk {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        std::fs::read(self.path(path).ok()?).ok()
    }

    fn list(&self, dir: &str) -> Vec<String> {
        let path = if dir.is_empty() {
            self.root.clone()
        } else {
            let Ok(path) = self.path(dir) else {
                return Vec::new();
            };
            path
        };
        let mut names: Vec<String> = std::fs::read_dir(path)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| !n.starts_with('.'))
            .collect();
        names.sort();
        names
    }

    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        use std::io::Write as _;
        let target = self.path(path)?;
        let dir = target.parent().ok_or("a chat file has no folder")?;
        Self::make_dir(dir)?;
        let name = target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file");
        let temp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            options.mode(0o600);
        }
        let written = options
            .open(&temp)
            .and_then(|mut file| {
                file.write_all(bytes)?;
                file.sync_all()
            })
            .and_then(|()| std::fs::rename(&temp, &target));
        if let Err(e) = written {
            let _ = std::fs::remove_file(&temp);
            return Err(format!("a chat file could not be written: {}", e.kind()));
        }
        Ok(())
    }

    fn append(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        use std::io::Write as _;
        let target = self.path(path)?;
        Self::make_dir(target.parent().ok_or("a chat file has no folder")?)?;
        let mut options = std::fs::OpenOptions::new();
        options.append(true).create(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            options.mode(0o600);
        }
        options
            .open(&target)
            .and_then(|mut file| file.write_all(bytes))
            .map_err(|e| format!("a chat file could not be written: {}", e.kind()))
    }

    fn remove(&mut self, path: &str) -> Result<(), String> {
        match std::fs::remove_file(self.path(path)?) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("a chat file could not be removed: {}", e.kind())),
        }
    }

    fn remove_all(&mut self) -> Result<(), String> {
        match std::fs::remove_dir_all(&self.root) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!(
                "the chat folder could not be removed: {}",
                e.kind()
            )),
        }
    }
}
