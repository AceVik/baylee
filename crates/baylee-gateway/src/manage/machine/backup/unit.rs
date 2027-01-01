//! How the backups of a server with the helper `baylee-orders` stand
//! (`BAYLEE_HOST_ORDERS`, `baylee_ops::orders`). Once a minute it writes down
//! whether there is a unit that makes them, whether it runs, and how its last run
//! ended. Where it knows of a run, it speaks; the stamp adds what it knows of the
//! same run: its size, and when one was last restored.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use serde::Deserialize;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use super::{BackupNow, STAMP};
use crate::blocks::iso;

static UNIT: LazyLock<Option<PathBuf>> = LazyLock::new(|| {
    std::env::var_os("BAYLEE_HOST_ORDERS")
        .filter(|path| !path.is_empty())
        .map(|dir| PathBuf::from(dir).join("out/backup.json"))
});
/// The most that is read of what it wrote.
const MOST: u64 = 4096;
/// The helper writes once a minute; what it said longer ago than this says
/// nothing of now.
const NOW: i64 = 5 * 60;
/// A stamp may be written so long after its unit has ended.
const AFTERWARDS: i64 = 60;

/// What the helper wrote, every moment in Unix seconds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
struct Unit {
    /// When it looked.
    at: i64,
    /// Whether there is one.
    #[serde(rename = "unit")]
    there: bool,
    /// Since when it runs.
    since: Option<i64>,
    /// When its last run ended, whether well, and how long it took.
    ended: Option<i64>,
    ok: Option<bool>,
    secs: Option<u64>,
    /// When the last that ended well did.
    good: Option<i64>,
}

/// What is known of backups here.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Known {
    /// Whether anybody tells of them.
    pub(crate) told_of: bool,
    /// The last one.
    pub(crate) last: Option<BackupNow>,
    /// Whether the server has a unit that makes them; none where no helper
    /// says, or has not looked lately.
    pub(crate) unit: Option<bool>,
    /// Since when one is being made.
    pub(crate) since: Option<String>,
    /// Whether the server's helper is to tell of them and has not yet: it does
    /// once a minute, and what it wrote is gone when the server starts anew.
    pub(crate) awaited: bool,
}

/// What is known now.
pub(crate) async fn known() -> Known {
    let unit = match UNIT.as_ref() {
        Some(told) => unit(told).await,
        None => None,
    };
    let stamp = match STAMP.as_ref() {
        Some(stamp) => stamp.now().await,
        None => None,
    };
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let silent = UNIT.is_some() && unit.is_none();
    Known {
        // A stamp that is named speaks for itself, there or gone.
        awaited: silent && STAMP.is_none(),
        ..joined(unit, stamp, STAMP.is_some(), now)
    }
}

/// The last backup alone.
pub(crate) async fn last() -> Option<BackupNow> {
    known().await.last
}

fn joined(unit: Option<Unit>, stamp: Option<BackupNow>, named: bool, now: i64) -> Known {
    let Some(unit) = unit else {
        return Known {
            told_of: named,
            last: stamp,
            ..Known::default()
        };
    };
    let moment = |at: i64| OffsetDateTime::from_unix_timestamp(at).ok().map(iso);
    let of_unit = unit.ended.and_then(|ended| {
        let secs = unit.secs.unwrap_or(0);
        let began = ended.saturating_sub_unsigned(secs);
        let same = stamp.as_ref().filter(|stamp| {
            OffsetDateTime::parse(&stamp.at, &Rfc3339).is_ok_and(|at| {
                (began..=ended.saturating_add(AFTERWARDS)).contains(&at.unix_timestamp())
            })
        });
        let ok = unit.ok.unwrap_or(false) && same.is_none_or(|stamp| stamp.ok);
        let good = unit.good.filter(|good| ok || *good < ended);
        Some(BackupNow {
            at: moment(ended)?,
            ok,
            good_at: good
                .and_then(moment)
                .or_else(|| same.and_then(|stamp| stamp.good_at.clone())),
            bytes: same.and_then(|stamp| stamp.bytes),
            secs: Some(secs),
            tested_at: same.and_then(|stamp| stamp.tested_at.clone()),
            drill_ok: same.and_then(|stamp| stamp.drill_ok),
        })
    });
    let looked_now = now.saturating_sub(unit.at) < NOW;
    Known {
        told_of: named || unit.there,
        last: of_unit.or(stamp),
        unit: looked_now.then_some(unit.there),
        since: unit.since.filter(|_| looked_now).and_then(moment),
        awaited: false,
    }
}

/// What the helper wrote; none where it wrote nothing that can be read.
async fn unit(told: &Path) -> Option<Unit> {
    use tokio::io::AsyncReadExt as _;
    let file = tokio::fs::File::open(told).await.ok()?;
    let mut text = Vec::new();
    file.take(MOST).read_to_end(&mut text).await.ok()?;
    serde_json::from_slice(&text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stamped(at: &str) -> BackupNow {
        BackupNow {
            at: at.into(),
            ok: true,
            good_at: Some(at.into()),
            bytes: Some(7),
            secs: Some(50),
            tested_at: Some("2026-12-27T03:00:00Z".into()),
            drill_ok: Some(true),
        }
    }

    /// The unit ran from 18:17:00 to 18:18:00 on 29 December 2026.
    fn ran() -> Unit {
        Unit {
            at: 1_798_568_300,
            there: true,
            since: None,
            ended: Some(1_798_568_280),
            ok: Some(true),
            secs: Some(60),
            good: Some(1_798_568_280),
        }
    }

    #[test]
    fn the_unit_speaks_and_the_stamp_of_the_same_run_adds_to_it() {
        let now = 1_798_568_310;
        let both = joined(
            Some(ran()),
            Some(stamped("2026-12-29T18:17:58Z")),
            true,
            now,
        );
        assert_eq!(
            (both.told_of, both.unit, &both.since),
            (true, Some(true), &None)
        );
        let last = both.last.expect("a backup");
        assert_eq!(last.at, "2026-12-29T18:18:00Z");
        assert_eq!(last.good_at.as_deref(), Some("2026-12-29T18:18:00Z"));
        assert_eq!((last.ok, last.bytes, last.secs), (true, Some(7), Some(60)));
        assert_eq!(last.tested_at.as_deref(), Some("2026-12-27T03:00:00Z"));

        // One of another run, or of another service, adds nothing.
        for other in ["2026-12-29T18:16:59Z", "2026-12-29T18:20:00Z"] {
            let last = joined(Some(ran()), Some(stamped(other)), true, now).last;
            let last = last.expect("a backup");
            assert_eq!(
                (last.at.as_str(), last.bytes),
                ("2026-12-29T18:18:00Z", None)
            );
        }
        // A run that ended well and says itself that it did not.
        let mut bad = stamped("2026-12-29T18:18:00Z");
        bad.ok = false;
        bad.good_at = Some("2026-12-29T17:18:00Z".into());
        let last = joined(Some(ran()), Some(bad), true, now).last.expect("one");
        assert!(!last.ok);
        assert_eq!(last.good_at.as_deref(), Some("2026-12-29T17:18:00Z"));
    }

    #[test]
    fn a_unit_that_failed_runs_never_ran_or_is_not_there_is_told_as_it_is() {
        let now = 1_798_568_310;
        let failed = Unit {
            ok: Some(false),
            good: Some(1_798_564_680),
            ..ran()
        };
        let last = joined(Some(failed), None, false, now).last.expect("one");
        assert!(!last.ok);
        assert_eq!(last.good_at.as_deref(), Some("2026-12-29T17:18:00Z"));

        let runs = Unit {
            since: Some(1_798_568_290),
            ..ran()
        };
        let known = joined(Some(runs.clone()), None, false, now);
        assert_eq!(known.since.as_deref(), Some("2026-12-29T18:18:10Z"));
        assert!(known.last.is_some(), "and the one before");
        let known = joined(Some(runs), None, false, now + 3600);
        assert_eq!((known.unit, known.since), (None, None), "an hour ago");
        assert!(known.told_of, "and a backup that is late is a notice");

        let never = Unit {
            at: now,
            there: true,
            ..Unit::default()
        };
        let known = joined(Some(never), None, false, now);
        assert_eq!((known.told_of, known.last), (true, None));

        let none = Unit {
            at: now,
            ..Unit::default()
        };
        let none = joined(Some(none), None, false, now);
        assert_eq!(
            (none.told_of, none.unit, none.last),
            (false, Some(false), None)
        );
        let stamp = Some(stamped("2026-12-29T18:17:58Z"));
        let known = joined(None, stamp.clone(), true, now);
        assert_eq!((known.told_of, known.unit), (true, None));
        assert_eq!(known.last, stamp);
    }

    #[tokio::test]
    async fn what_the_helper_wrote_is_read_and_anything_else_is_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let told = dir.path().join("backup.json");
        assert_eq!(unit(&told).await, None);
        std::fs::write(&told, "{\"at\": 5, \"unit\": tr").unwrap();
        assert_eq!(unit(&told).await, None);
        std::fs::write(
            &told,
            r#"{"at": 5, "unit": true, "since": null, "ended": null, "ok": null,
                "secs": null, "good": null}"#,
        )
        .unwrap();
        let read = unit(&told).await.expect("a unit");
        assert_eq!((read.at, read.there, read.ended), (5, true, None));
    }
}
