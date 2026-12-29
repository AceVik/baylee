//! The last backup, as whoever makes them says. The gateway makes none and reads
//! one file (`BAYLEE_BACKUP_STAMP`), which is written when one is finished: that
//! it was written says when, and what stands in it says the rest. Without the
//! file, or where nobody named one, nothing is known of backups, which is no
//! good sign.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::blocks::iso;

static STAMP: LazyLock<Option<PathBuf>> = LazyLock::new(|| {
    std::env::var_os("BAYLEE_BACKUP_STAMP")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
});
/// The most that is read of it.
const MOST: u64 = 4096;

/// What may stand in the file: JSON, every line of it optional, and an empty
/// file is what it was before there were any. Something else in it is no reason
/// to say nothing of the backup.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Stamp {
    /// Whether this backup came to a good end; one that says nothing did.
    ok: Option<bool>,
    /// How large it is, in bytes.
    bytes: Option<u64>,
    /// How long it took, in seconds.
    secs: Option<u64>,
    /// When the last that came to a good end was finished, RFC 3339.
    good_at: Option<String>,
    /// When one was last restored and found whole, RFC 3339.
    tested_at: Option<String>,
}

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
}

/// Whether whoever runs this gateway named the file.
pub(crate) fn told_of() -> bool {
    STAMP.is_some()
}

/// What is known of the last backup.
pub(crate) async fn last() -> Option<BackupNow> {
    at(STAMP.as_ref()?).await
}

async fn at(stamp: &Path) -> Option<BackupNow> {
    use tokio::io::AsyncReadExt as _;
    let file = tokio::fs::File::open(stamp).await.ok()?;
    let about = file.metadata().await.ok()?;
    if !about.is_file() {
        return None;
    }
    let written = iso(OffsetDateTime::from(about.modified().ok()?));
    let mut text = Vec::new();
    file.take(MOST).read_to_end(&mut text).await.ok()?;
    let said: Stamp = serde_json::from_slice(&text).unwrap_or_default();
    let ok = said.ok.unwrap_or(true);
    let moment = |said: Option<String>| {
        let at = OffsetDateTime::parse(&said?, &Rfc3339).ok()?;
        Some(iso(at.to_offset(time::UtcOffset::UTC)))
    };
    Some(BackupNow {
        good_at: if ok {
            Some(written.clone())
        } else {
            moment(said.good_at)
        },
        at: written,
        ok,
        bytes: said.bytes,
        secs: said.secs,
        tested_at: moment(said.tested_at),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn said(text: &str) -> Option<BackupNow> {
        let dir = tempfile::tempdir().unwrap();
        let stamp = dir.path().join("stamp");
        std::fs::write(&stamp, text).unwrap();
        at(&stamp).await
    }

    #[tokio::test]
    async fn a_file_that_says_nothing_is_a_good_backup_of_its_own_time() {
        for text in ["", "done\n", "[1]", "{\"bytes\": \"many\"}"] {
            let backup = said(text).await.expect("a backup");
            assert!(backup.ok, "{text:?}");
            assert_eq!(backup.good_at.as_ref(), Some(&backup.at), "{text:?}");
            assert_eq!(
                (backup.bytes, backup.secs, backup.tested_at),
                (None, None, None)
            );
        }
        assert_eq!(at(Path::new("/nowhere/stamp")).await, None);
        assert_eq!(at(&std::env::temp_dir()).await, None);
    }

    #[tokio::test]
    async fn one_that_failed_says_when_the_last_good_one_was() {
        let backup = said(
            r#"{"ok": false, "secs": 12, "good_at": "2026-12-28T04:00:00+01:00",
                "tested_at": "yesterday", "host": "somewhere"}"#,
        )
        .await
        .expect("a backup");
        assert!(!backup.ok);
        assert_eq!(backup.good_at.as_deref(), Some("2026-12-28T03:00:00Z"));
        assert_eq!((backup.secs, backup.tested_at), (Some(12), None));
        let good = said(r#"{"ok": true, "bytes": 5, "tested_at": "2026-12-27T03:00:00Z"}"#)
            .await
            .expect("a backup");
        assert_eq!(good.bytes, Some(5));
        assert_eq!(good.tested_at.as_deref(), Some("2026-12-27T03:00:00Z"));
    }
}
