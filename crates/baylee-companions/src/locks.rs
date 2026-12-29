//! Who is at work on a state directory, said with locks. The kernel takes one
//! back when its holder ends, however that ends, so nothing here can be wrong
//! about a process that is gone, and a full disk is in nobody's way once the
//! files are there.
//!
//! The program an operator started and the releases it starts share them, as
//! they share the record: a name here keeps its meaning.

use crate::parts::STATE_DIR_VAR;
use std::fs::{File, TryLockError};
use std::io;
use std::path::Path;

/// Held by the one program an operator started here.
const ALONE: &str = ".alone";
/// Shared by whoever a program like that started: the supervisor of another
/// release, and the gateway while it still stores its games.
const AT_WORK: &str = ".at-work";
/// Held by a release on trial from when it has come up.
const CAME_UP: &str = ".came-up";

fn open(state: &Path, name: &str) -> io::Result<File> {
    crate::store::lock_file(&state.join(name))
}

/// Makes the files, while there is room.
pub(crate) fn prepare(state: &Path) {
    for name in [ALONE, AT_WORK, CAME_UP] {
        if let Err(e) = open(state, name) {
            tracing::warn!("{}: {e}", state.join(name).display());
        }
    }
}

/// Takes `state` for this program alone, for as long as the file is held.
/// `None` where the place knows no locks: then nobody is kept out.
///
/// # Errors
/// One sentence: somebody else is at work there.
pub(crate) fn alone(state: &Path) -> Result<Option<File>, String> {
    let taken = open(state, ALONE).and_then(|file| match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e),
    });
    match taken {
        Ok(Some(file)) => Ok(Some(file)),
        Ok(None) => Err(format!(
            "a Baylee gateway is at work on {} already, so this one ends; a second one needs a \
             directory of its own ({STATE_DIR_VAR})",
            state.display()
        )),
        Err(e) => {
            tracing::warn!("{} cannot be locked: {e}", state.display());
            Ok(None)
        }
    }
}

/// Says that this process, which the program in charge of `state` started, is
/// still there, for as long as the file is held.
#[must_use]
pub fn at_work(state: &Path) -> Option<File> {
    let file = open(state, AT_WORK).ok()?;
    file.lock_shared().ok()?;
    Some(file)
}

/// Whether nobody of an earlier start is left.
pub(crate) fn vacant(state: &Path) -> bool {
    free(state, AT_WORK)
}

/// Says that this release has come up, for as long as the file is held.
pub(crate) fn came_up(state: &Path) -> Option<File> {
    let file = open(state, CAME_UP).ok()?;
    file.lock().ok()?;
    Some(file)
}

/// Whether the release that runs has said so.
pub(crate) fn is_up(state: &Path) -> bool {
    !free(state, CAME_UP)
}

/// Whether nobody holds it; where that cannot be asked, nobody does.
fn free(state: &Path, name: &str) -> bool {
    open(state, name).map_or(true, |file| {
        !matches!(file.try_lock(), Err(TryLockError::WouldBlock))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lock_ends_with_whoever_holds_it() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path();
        assert!(vacant(state) && !is_up(state), "nothing is there yet");
        prepare(state);
        let first = alone(state).unwrap();
        assert!(first.is_some());
        let why = alone(state).unwrap_err();
        assert!(why.contains(STATE_DIR_VAR), "{why}");
        drop(first);
        assert!(alone(state).unwrap().is_some());

        let (one, two) = (at_work(state), at_work(state));
        drop(one);
        assert!(!vacant(state));
        drop(two);
        assert!(vacant(state));

        let up = came_up(state);
        assert!(is_up(state));
        drop(up);
        assert!(!is_up(state));
    }
}
