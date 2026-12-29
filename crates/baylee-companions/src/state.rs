//! The state directory: this user's own folder for the packages and the
//! record of updates.

use crate::parts::STATE_DIR_VAR;
use std::path::PathBuf;

/// Where the state directory is by the environment: the operator's own
/// (`BAYLEE_STATE_DIR`), systemd's, else the user's; root's is the system's
/// `/var/lib/baylee`.
#[must_use]
pub fn place(env: impl Fn(&str) -> Option<String>, root: bool) -> Option<PathBuf> {
    let dir = |name: &str| {
        env(name)
            .and_then(|dirs| dirs.split(':').next().map(PathBuf::from))
            .filter(|dir| dir.is_absolute())
    };
    if let Some(named) = env(STATE_DIR_VAR).filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(named));
    }
    if let Some(systemd) = dir("STATE_DIRECTORY") {
        // systemd's own may be a link of root's making (`DynamicUser=`).
        return Some(std::fs::canonicalize(&systemd).unwrap_or(systemd));
    }
    if root {
        return Some(PathBuf::from("/var/lib/baylee"));
    }
    if cfg!(target_os = "macos") {
        return dir("HOME").map(|home| home.join("Library/Application Support/Baylee Gateway"));
    }
    dir("XDG_STATE_HOME")
        .or_else(|| dir("HOME").map(|home| home.join(".local/state")))
        .map(|state| state.join("baylee"))
}

/// Whether this process is root.
#[must_use]
pub fn is_root() -> bool {
    #[cfg(unix)]
    return rustix::process::geteuid().is_root();
    #[cfg(not(unix))]
    false
}

/// Makes the state directory where it is missing (mode 0700) and checks that
/// nobody but this user can change what lies in it: programs are started from
/// there.
///
/// # Errors
/// One sentence: no such place, not makeable, a link, somebody else's, or
/// writable by others.
#[cfg(unix)]
pub fn open(place: Option<PathBuf>) -> Result<PathBuf, String> {
    use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};
    let dir = place.ok_or_else(|| format!("no home directory; set {STATE_DIR_VAR}"))?;
    if !dir.is_absolute() {
        return Err(format!("{} is not an absolute path", dir.display()));
    }
    let made = std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir);
    made.map_err(|e| format!("{} cannot be made: {e}", dir.display()))?;
    let own = rustix::process::geteuid().as_raw();
    let about = std::fs::symlink_metadata(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if !about.is_dir() {
        return Err(format!("{} is a link or no directory", dir.display()));
    }
    if about.uid() != own {
        return Err(format!("{} belongs to another user", dir.display()));
    }
    if about.mode() & 0o022 != 0 {
        return Err(format!(
            "{} may be written by others (chmod go-w)",
            dir.display()
        ));
    }
    // Whoever may write its parent could put another in its place, unless
    // the parent keeps everybody to their own (`/tmp`).
    if let Some(parent) = dir.parent()
        && let Ok(about) = std::fs::metadata(parent)
        && about.mode() & 0o022 != 0
        && about.mode() & 0o1000 == 0
        && about.uid() != own
    {
        return Err(format!("{} may be written by others", parent.display()));
    }
    tempfile::tempfile_in(&dir).map_err(|e| format!("{} takes no file: {e}", dir.display()))?;
    Ok(dir)
}

/// No package runs here, so nothing is kept.
///
/// # Errors
/// Always.
#[cfg(not(unix))]
pub fn open(_: Option<PathBuf>) -> Result<PathBuf, String> {
    Err("there is no server package for this system".into())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt as _;

    fn at(set: &[(&str, &str)], root: bool) -> Option<PathBuf> {
        place(
            |name| {
                set.iter()
                    .find(|(n, _)| *n == name)
                    .map(|(_, v)| (*v).to_owned())
            },
            root,
        )
    }

    #[test]
    fn root_keeps_its_own_and_a_name_wins() {
        assert_eq!(
            at(&[("HOME", "/root")], true),
            Some("/var/lib/baylee".into())
        );
        assert_eq!(
            at(
                &[("BAYLEE_STATE_DIR", "/srv/b"), ("STATE_DIRECTORY", "/x")],
                true
            ),
            Some("/srv/b".into())
        );
        assert_eq!(
            at(&[("STATE_DIRECTORY", "/nowhere/a:/nowhere/b")], false),
            Some("/nowhere/a".into())
        );
        assert_eq!(at(&[], false), None);
        let home = at(&[("HOME", "/home/x")], false).unwrap();
        assert!(home.starts_with("/home/x"), "{}", home.display());
    }

    #[test]
    fn a_directory_others_can_change_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let fresh = dir.path().join("a/b");
        assert_eq!(open(Some(fresh.clone())), Ok(fresh.clone()));
        let mode = std::fs::metadata(&fresh).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);

        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&fresh, &link).unwrap();
        assert!(open(Some(link)).unwrap_err().contains("link"));

        std::fs::set_permissions(&fresh, std::fs::Permissions::from_mode(0o770)).unwrap();
        assert!(open(Some(fresh)).unwrap_err().contains("by others"));
        assert!(open(Some("relative".into())).is_err());
        assert!(open(None).is_err());
    }
}
