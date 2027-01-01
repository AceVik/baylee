//! The last backup, as whoever makes them says. The gateway makes none and reads
//! one file (`BAYLEE_BACKUP_STAMP`), which is written when one is finished: that
//! it was written says when, and what stands in it says the rest; and beside it
//! what the server's helper says of the unit that makes them ([`unit`]). Without
//! either, or where nobody named one, nothing is known of backups, which is no
//! good sign.

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, SystemTime};

use parking_lot::Mutex;
use serde::Serialize;
use serde_json::Value;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::blocks::iso;

mod unit;

pub(crate) use unit::{Known, known, last};

static STAMP: LazyLock<Option<Stamp>> = LazyLock::new(|| {
    std::env::var_os("BAYLEE_BACKUP_STAMP")
        .filter(|path| !path.is_empty())
        .map(|path| Stamp::at(PathBuf::from(path)))
});
/// The most that is read of it.
const MOST: u64 = 64 * 1024;
/// A file that is empty or breaks off is being written, for so long after it was
/// last touched.
const WRITING: Duration = Duration::from_secs(10);
/// How long writing it takes at most: so long is waited where nothing is known of
/// what it said before.
const WRITES: Duration = Duration::from_millis(500);
/// How long whoever asks waits for a disk that does not answer.
const PATIENCE: Duration = Duration::from_secs(2);

/// A backup.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct BackupNow {
    /// @description When the last one was finished, good or not.
    /// @openapi format: date-time
    pub(crate) at: String,
    /// @description Whether it came to a good end.
    pub(crate) ok: bool,
    /// @description When the last one that did was finished; `null` where that is
    /// not known.
    /// @openapi format: date-time
    pub(crate) good_at: Option<String>,
    /// @description Its size, in bytes, where whoever makes them says so.
    pub(crate) bytes: Option<u64>,
    /// @description How long it took, in seconds.
    pub(crate) secs: Option<u64>,
    /// @description When one was last restored and found whole.
    /// @openapi format: date-time
    pub(crate) tested_at: Option<String>,
    /// @description How the last restore drill ended, if reported.
    pub(crate) drill_ok: Option<bool>,
}

/// The file, and what it said when it was last whole.
struct Stamp {
    path: PathBuf,
    /// Held by whoever reads it.
    turn: Arc<tokio::sync::Mutex<()>>,
    said: Mutex<Option<BackupNow>>,
}

impl Stamp {
    fn at(path: PathBuf) -> Self {
        Self {
            path,
            turn: Arc::default(),
            said: Mutex::default(),
        }
    }

    /// What it says; while it is being written, or its disk does not answer, what
    /// it said before.
    async fn now(&self) -> Option<BackupNow> {
        let read = async {
            let turn = Arc::clone(&self.turn).lock_owned().await;
            let path = self.path.clone();
            let known = self.said.lock().is_some();
            tokio::task::spawn_blocking(move || {
                let _turn = turn;
                let said = read(&path);
                if known || !matches!(said, Some((_, false))) {
                    return said;
                }
                std::thread::sleep(WRITES);
                read(&path)
            })
            .await
        };
        let Ok(Ok(read)) = tokio::time::timeout(PATIENCE, read).await else {
            return self.said.lock().clone();
        };
        let mut said = self.said.lock();
        match read {
            Some((backup, false)) => {
                let before = said.clone();
                before.or(Some(backup))
            }
            whole => {
                *said = whole.map(|(backup, _)| backup);
                said.clone()
            }
        }
    }
}

/// What the file says, and whether that is all of it or it is being written.
fn read(stamp: &Path) -> Option<(BackupNow, bool)> {
    use std::io::Read as _;
    let file = std::fs::File::open(stamp).ok()?;
    let about = file.metadata().ok()?;
    if !about.is_file() {
        return None;
    }
    let written = about.modified().ok()?;
    let mut text = Vec::new();
    file.take(MOST).read_to_end(&mut text).ok()?;
    let new = SystemTime::now()
        .duration_since(written)
        .is_ok_and(|age| age < WRITING);
    let (said, broken) = said(&text);
    let ok = said
        .get("ok")
        .map_or(!broken, |ok| *ok == Value::Bool(true));
    let written = iso(OffsetDateTime::from(written));
    let moment = |what: &str| {
        let at = OffsetDateTime::parse(said.get(what)?.as_str()?, &Rfc3339).ok()?;
        Some(iso(at.to_offset(time::UtcOffset::UTC)))
    };
    let number = |what: &str| said.get(what)?.as_u64();
    let backup = BackupNow {
        good_at: if ok {
            Some(written.clone())
        } else {
            moment("good_at")
        },
        at: written,
        ok,
        bytes: number("bytes"),
        secs: number("secs"),
        tested_at: moment("tested_at"),
        drill_ok: said.get("drill_ok").and_then(Value::as_bool),
    };
    Some((backup, !(new && (broken || text.is_empty()))))
}

/// What may stand in the file: a JSON object, each field of it optional: `ok`,
/// whether this backup came to a good end, `bytes` and `secs`, how large it is
/// and how long it took, `good_at`, when the last that came to a good end was
/// finished, and `tested_at`, when one was last restored and found whole, both in
/// RFC 3339. A file that is empty or says something else is what it was before
/// there were any: a backup that came to a good end when it was written. One that
/// breaks off within an object is none.
fn said(text: &[u8]) -> (Value, bool) {
    match serde_json::from_slice(text) {
        Ok(said) => (said, false),
        Err(_) => (Value::Null, text.trim_ascii_start().starts_with(b"{")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The file with `text` in it, written `secs` ago.
    struct File {
        _dir: tempfile::TempDir,
        stamp: Stamp,
    }

    impl File {
        fn new(text: &str, secs: u64) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let stamp = Stamp::at(dir.path().join("stamp"));
            let file = Self { _dir: dir, stamp };
            file.write(text, secs);
            file
        }

        fn write(&self, text: &str, secs: u64) {
            std::fs::write(&self.stamp.path, text).unwrap();
            let file = std::fs::File::options().write(true).open(&self.stamp.path);
            let at = SystemTime::now() - Duration::from_secs(secs);
            file.unwrap().set_modified(at).unwrap();
        }
    }

    #[tokio::test]
    async fn a_file_that_says_nothing_is_a_good_backup_of_its_own_time() {
        for (text, secs) in [
            ("", 60),
            ("done\n", 0),
            ("[1]", 0),
            (r#"{"bytes": "many"}"#, 0),
        ] {
            let backup = File::new(text, secs).stamp.now().await.expect("a backup");
            assert!(backup.ok, "{text:?}");
            assert_eq!(backup.good_at.as_ref(), Some(&backup.at), "{text:?}");
            assert_eq!(
                (backup.bytes, backup.secs, backup.tested_at),
                (None, None, None)
            );
        }
        assert_eq!(Stamp::at("/nowhere/stamp".into()).now().await, None);
        assert_eq!(Stamp::at(std::env::temp_dir()).now().await, None);
    }

    #[tokio::test]
    async fn one_that_failed_says_when_the_last_good_one_was() {
        let failed = File::new(
            r#"{"ok": false, "secs": 12, "good_at": "2026-12-28T04:00:00+01:00",
                "tested_at": "yesterday", "host": "somewhere"}"#,
            0,
        );
        let backup = failed.stamp.now().await.expect("a backup");
        assert!(!backup.ok);
        assert_eq!(backup.good_at.as_deref(), Some("2026-12-28T03:00:00Z"));
        assert_eq!((backup.secs, backup.tested_at), (Some(12), None));
        let good =
            r#"{"ok": true, "bytes": 5, "tested_at": "2026-12-27T03:00:00Z", "drill_ok": false}"#;
        failed.write(good, 0);
        let good = failed.stamp.now().await.expect("a backup");
        assert_eq!((good.ok, good.bytes), (true, Some(5)));
        assert_eq!(good.drill_ok, Some(false));
        assert_eq!(good.tested_at.as_deref(), Some("2026-12-27T03:00:00Z"));
    }

    /// Whatever way it breaks off, it is never read as a good one.
    #[tokio::test]
    async fn one_that_is_half_written_is_no_good_backup() {
        let whole = r#"{"ok": false, "secs": 12}"#;
        for end in 1..whole.len() {
            let backup = File::new(&whole[..end], 60).stamp.now().await;
            assert!(!backup.expect("a backup").ok, "{}", &whole[..end]);
        }
        for ok in ["null", "1", r#""yes""#, r#""true""#] {
            let backup = File::new(&format!(r#"{{"ok": {ok}}}"#), 60)
                .stamp
                .now()
                .await;
            assert!(!backup.expect("a backup").ok, "{ok}");
        }
        // Nothing is known yet, and the rest of it comes in a moment or never.
        for half in ["", &whole[..9]] {
            let file = File::new(half, 0);
            let backup = file.stamp.now().await.expect("a backup");
            assert_eq!(backup.ok, half.is_empty(), "{half:?}");
            let file = File::new(half, 0);
            let (path, all) = (file.stamp.path.clone(), whole.to_owned());
            let writes = std::thread::spawn(move || {
                std::thread::sleep(WRITES / 5);
                std::fs::write(path, all).unwrap();
            });
            let backup = file.stamp.now().await.expect("a backup");
            assert_eq!((backup.ok, backup.secs), (false, Some(12)), "{half:?}");
            writes.join().unwrap();
        }
    }

    #[tokio::test]
    async fn while_it_is_written_the_one_before_is_told() {
        let file = File::new(r#"{"ok": true, "bytes": 5}"#, 90_000);
        let before = file.stamp.now().await;
        for half in ["", "{", r#"{"ok": fal"#] {
            file.write(half, 0);
            assert_eq!(file.stamp.now().await, before, "{half:?}");
        }
        file.write(r#"{"ok": fal"#, 11);
        let broken = file.stamp.now().await.expect("a backup");
        assert!(!broken.ok && broken.good_at.is_none());
        // A disk that does not answer.
        file.write(r#"{"ok": true, "bytes": 6}"#, 0);
        let turn = file.stamp.turn.lock().await;
        assert_eq!(file.stamp.now().await, Some(broken));
        drop(turn);
        assert_eq!(file.stamp.now().await.and_then(|of| of.bytes), Some(6));
    }
}
