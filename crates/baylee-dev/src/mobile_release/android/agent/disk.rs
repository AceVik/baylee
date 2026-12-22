//! What the agent deletes, all of it directly in its own directory and only
//! while it holds the lock.
use crate::mobile_release::android::PREPARED;
use anyhow::Result;
use std::{
    fs,
    io::{Read as _, Seek as _, SeekFrom},
    path::Path,
    time::SystemTime,
};

pub(super) const CLONE: &str = ".tag-";
/// The work of a run that was killed: its clone, the build's scratch, a
/// package that was not finished and a state that was not put in place.
const STALE: [&str; 4] = [CLONE, ".training-", ".signed-", ".state-"];
/// How many releases' signed packages stay.
const KEEP: usize = 3;

pub(super) fn sweep(dir: &Path) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        if STALE
            .iter()
            .any(|stale| name.to_string_lossy().starts_with(stale))
        {
            // `file_type` does not follow a link, and a link is only unlinked.
            if entry.file_type()?.is_dir() {
                fs::remove_dir_all(entry.path())?;
            } else {
                fs::remove_file(entry.path())?;
            }
        }
    }
    Ok(())
}

/// After `sha`'s package was handed over: its unsigned build, and the signed
/// packages of releases long out.
pub(super) fn prune(dir: &Path, sha: &str) -> Result<()> {
    let mut signed = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if !entry.file_type()?.is_dir() || !is_commit(&name) {
            continue;
        }
        if let Ok(package) = entry.path().join("android").symlink_metadata()
            && package.is_dir()
        {
            signed.push((package.modified()?, name.clone()));
        }
        let unsigned = entry.path().join(PREPARED);
        if name == sha && unsigned.symlink_metadata().is_ok_and(|meta| meta.is_dir()) {
            fs::remove_dir_all(unsigned)?;
        }
    }
    for old in surplus(signed) {
        fs::remove_dir_all(dir.join(old))?;
    }
    Ok(())
}

fn is_commit(name: &str) -> bool {
    name.len() == 40 && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn surplus(mut signed: Vec<(SystemTime, String)>) -> Vec<String> {
    signed.sort_by(|a, b| b.cmp(a));
    signed
        .into_iter()
        .skip(KEEP)
        .map(|(_, name)| name)
        .collect()
}

/// Shortens a log over `limit` bytes to its last quarter. launchd appends to
/// the same file, so it is written in place and not replaced.
pub(super) fn cap(log: &Path, limit: u64) -> Result<()> {
    let Ok(mut file) = fs::File::open(log) else {
        return Ok(());
    };
    let size = file.metadata()?.len();
    if size > limit {
        file.seek(SeekFrom::Start(size - limit / 4))?;
        let mut tail = Vec::new();
        file.read_to_end(&mut tail)?;
        let line = tail.iter().position(|&b| b == b'\n').map_or(0, |at| at + 1);
        fs::write(log, &tail[line..])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn only_a_killed_runs_leftovers_are_swept() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        for name in [
            ".tag-a/target",
            ".training-b/x",
            ".signed-c",
            "aa/.signed-d",
        ] {
            fs::create_dir_all(at(name)).unwrap();
        }
        for name in [".state-e", "v0.4.5.json", "worker.lock"] {
            fs::write(at(name), "").unwrap();
        }
        std::os::unix::fs::symlink(at("aa"), at(".tag-link")).unwrap();
        sweep(dir.path()).unwrap();
        let mut left: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(left, ["aa", "v0.4.5.json", "worker.lock"]);
        assert!(at("aa/.signed-d").is_dir(), "only the directory itself");
    }

    #[test]
    fn the_newest_three_signed_packages_stay() {
        let at = |seconds, name: &str| {
            let time = SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
            (time, name.to_owned())
        };
        let four = vec![at(1, "old"), at(4, "d"), at(2, "b"), at(3, "c")];
        assert_eq!(surplus(four), ["old"]);
        assert!(surplus(vec![at(1, "a"), at(2, "b"), at(3, "c")]).is_empty());
    }

    #[test]
    fn a_handed_over_release_keeps_its_signed_package_only() {
        let dir = tempfile::tempdir().unwrap();
        let shas = ["a", "b", "c", "d"].map(|c| c.repeat(40));
        for (age, sha) in shas.iter().enumerate() {
            for part in ["android", PREPARED] {
                fs::create_dir_all(dir.path().join(sha).join(part)).unwrap();
            }
            let time = SystemTime::now() - Duration::from_secs(1000 * age as u64);
            fs::File::open(dir.path().join(sha).join("android"))
                .unwrap()
                .set_modified(time)
                .unwrap();
        }
        let mine = dir.path().join("mine/android");
        fs::create_dir_all(&mine).unwrap();
        let mine = fs::File::open(mine).unwrap();
        mine.set_modified(SystemTime::UNIX_EPOCH).unwrap();
        prune(dir.path(), &shas[0]).unwrap();
        let has = |sha: &str, part: &str| dir.path().join(sha).join(part).is_dir();
        assert!(has(&shas[0], "android") && !has(&shas[0], PREPARED));
        assert!(has(&shas[1], PREPARED), "another release may still need it");
        assert!(!dir.path().join(&shas[3]).exists());
        assert!(has("mine", "android"), "not a commit, not the agent's");
    }

    #[test]
    fn a_long_log_keeps_its_last_lines() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("log");
        cap(&log, 100).unwrap();
        fs::write(&log, "0123456789\n".repeat(9)).unwrap();
        cap(&log, 100).unwrap();
        assert_eq!(fs::metadata(&log).unwrap().len(), 99);
        fs::write(&log, "0123456789\n".repeat(10)).unwrap();
        cap(&log, 100).unwrap();
        assert_eq!(fs::read_to_string(&log).unwrap(), "0123456789\n".repeat(2));
    }
}
