//! The gateway session bearer: read from a private file or the first line of
//! stdin, never from an argument or the environment, never printed.

use anyhow::{Context as _, Result, bail};
use std::io::BufRead as _;
use std::path::Path;

/// The bearer. Its `Debug` hides it.
#[derive(Clone)]
pub struct Session(String);

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Session(..)")
    }
}

impl Session {
    /// The value for an `Authorization` header.
    #[must_use]
    pub fn header(&self) -> String {
        format!("Bearer {}", self.0)
    }

    /// From the first line of `text`.
    ///
    /// # Errors
    /// When the line is empty or holds anything a header cannot.
    pub fn from_line(text: &str) -> Result<Self> {
        let line = text.lines().next().unwrap_or_default().trim();
        if line.is_empty() {
            bail!("the session is empty");
        }
        if !line.bytes().all(|b| b.is_ascii_graphic()) {
            bail!("the session holds a character a bearer cannot");
        }
        Ok(Self(line.to_owned()))
    }

    /// From a file only its owner may read (on Unix).
    ///
    /// # Errors
    /// When the file is readable by group or other, cannot be read, or holds
    /// no session.
    pub fn from_file(path: &Path) -> Result<Self> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = std::fs::metadata(path)
                .with_context(|| format!("reading {}", path.display()))?
                .permissions()
                .mode();
            if mode & 0o077 != 0 {
                bail!(
                    "{} is readable by group or other (mode {:o}); chmod 600 it",
                    path.display(),
                    mode & 0o777
                );
            }
        }
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Self::from_line(&text).with_context(|| format!("the session file {}", path.display()))
    }

    /// From the first line of stdin.
    ///
    /// # Errors
    /// When stdin gives no line or no session.
    pub fn from_stdin() -> Result<Self> {
        let mut line = String::new();
        std::io::stdin()
            .lock()
            .read_line(&mut line)
            .context("reading the session from stdin")?;
        Self::from_line(&line).context("the session on stdin")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_line_is_the_session() {
        let s = Session::from_line("abc.def\nignored\n").unwrap();
        assert_eq!(s.header(), "Bearer abc.def");
        assert_eq!(format!("{s:?}"), "Session(..)");
    }

    #[test]
    fn empty_and_odd_lines_are_refused() {
        assert!(Session::from_line("").is_err());
        assert!(Session::from_line("  \n").is_err());
        assert!(Session::from_line("a b").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn a_shared_file_is_refused() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("session");
        std::fs::write(&file, "tok\n").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(Session::from_file(&file).is_err());
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(Session::from_file(&file).unwrap().header(), "Bearer tok");
    }
}
