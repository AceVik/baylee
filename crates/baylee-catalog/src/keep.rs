//! A catalog that fills and refreshes itself: what is due, and doing it.
//!
//! A gateway calls [`keep`] every so often and nothing else. Everything it
//! has to remember between two calls stands in `catalog_meta`, so a restart
//! neither forgets that a download just failed nor asks for it again, and
//! two gateways on one database take turns ([`crate::lock`]).
//!
//! It downloads what `baylee-catalog` downloads, by the same code: the bulk
//! files alone, English unless the catalog already holds other languages.

use crate::ingest::{self, Feed, Refreshed, Source};
use crate::{Catalog, lock, upgrade};
use anyhow::{Context, Result};
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use std::time::Duration;

/// How old a table that this module read last may get.
const DAY: i64 = 24 * 60 * 60;
/// How old one may get that somebody else reads: a timer that runs
/// `baylee-catalog refresh` once a day, some minutes later every time, is
/// never met by a second download.
const PATIENCE: i64 = 36 * 60 * 60;
/// The pause after the first failure; every further one is three times as
/// long, up to [`LONGEST`].
const FIRST_PAUSE: i64 = 5 * 60;
const LONGEST: i64 = 12 * 60 * 60;
/// The most of an error that is kept for the operator.
const MOST_TROUBLE: usize = 300;

/// Keys of `catalog_meta`. `verdicts_read_at` is written with the verdicts
/// (`verdicts.rs`).
const NEXT_KEY: &str = "keep_next_try";
const FAILURES_KEY: &str = "keep_failures";
const TROUBLE_KEY: &str = "keep_trouble";
const UPGRADE_KEY: &str = "keep_upgrade_tried";

/// How the card table stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stand {
    /// Cards with a verdict on every format. None: no deck can be checked.
    pub cards: i64,
    /// Seconds since a feed was last read and taken, where one was.
    pub age: Option<i64>,
    /// Why the last feed's verdicts were not taken.
    pub refused: Option<String>,
    /// Seconds until the next attempt, after one that failed.
    pub waits: Option<i64>,
    /// Attempts that failed in a row.
    pub failures: u32,
    /// What went wrong with the last one.
    pub trouble: Option<String>,
    /// Whether [`keep`] read the feed that stands.
    ours: bool,
    /// Whether this build reads facts the stored printings lack.
    stale: bool,
}

impl Stand {
    /// Whether decks cannot be checked here at all.
    #[must_use]
    pub const fn empty(&self) -> bool {
        self.cards == 0
    }

    fn due(&self) -> Option<Task> {
        if self.waits.is_some_and(|left| left > 0) {
            return None;
        }
        // Counted by verdicts and not by printings: an import that was
        // interrupted leaves printings and no verdict.
        if self.empty() {
            return Some(Task::Import);
        }
        let most = if self.ours { DAY } else { PATIENCE };
        if self.age.is_some_and(|age| age < most) {
            return None;
        }
        // Even a table from an older build is left alone while it is fresh.
        Some(if self.stale {
            Task::Import
        } else {
            Task::Refresh
        })
    }
}

/// What there is to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    /// The whole feed: the table is empty, or was imported by a build that
    /// did not read all this one needs.
    Import,
    /// Verdicts and new printings.
    Refresh,
}

/// What a call of [`keep`] came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// Nothing is due.
    Fresh,
    /// Another process is importing.
    Elsewhere,
    /// The whole feed was read, with this many printings.
    Imported(usize),
    /// The daily refresh ran.
    Refreshed(Refreshed),
}

/// How the table stands now, by the database's clock.
///
/// # Errors
/// When the database fails.
pub async fn stand(catalog: &Catalog) -> Result<Stand> {
    let row = catalog
        .db
        .query_one_raw(Statement::from_string(
            DbBackend::Postgres,
            // A catalog from before `verdicts_read_at` knows the day alone,
            // and is taken for read at its start.
            "WITH m AS (SELECT key, value FROM catalog_meta), \
             t AS (SELECT extract(epoch FROM now())::bigint AS now) \
             SELECT t.now, (SELECT count(*) FROM card_legalities) AS cards, \
             COALESCE((SELECT value::bigint FROM m WHERE key = 'verdicts_read_at'), \
                      (SELECT extract(epoch FROM value::date AT TIME ZONE 'UTC')::bigint \
                       FROM m WHERE key = 'verdicts_read')) AS read_at, \
             (SELECT value FROM m WHERE key = 'verdicts_refused') AS refused, \
             (SELECT value::bigint FROM m WHERE key = 'keep_read_at') AS ours, \
             (SELECT value::bigint FROM m WHERE key = 'keep_next_try') AS next, \
             (SELECT value::int FROM m WHERE key = 'keep_failures') AS failures, \
             (SELECT value FROM m WHERE key = 'keep_trouble') AS trouble, \
             (SELECT value FROM m WHERE key = 'keep_upgrade_tried') AS tried \
             FROM t",
        ))
        .await
        .context("reading how the card table stands")?
        .context("the card table's state returned no row")?;
    let now: i64 = row.try_get("", "now")?;
    let read_at: Option<i64> = row.try_get("", "read_at")?;
    let ours: Option<i64> = row.try_get("", "ours")?;
    let next: Option<i64> = row.try_get("", "next")?;
    let tried: Option<String> = row.try_get("", "tried")?;
    let failures: Option<i32> = row.try_get("", "failures")?;
    Ok(Stand {
        cards: row.try_get("", "cards")?,
        age: read_at.map(|at| (now - at).max(0)),
        refused: row.try_get("", "refused")?,
        waits: next.map(|at| at - now).filter(|left| *left > 0),
        failures: failures.and_then(|n| u32::try_from(n).ok()).unwrap_or(0),
        trouble: row.try_get("", "trouble")?,
        ours: read_at.is_some() && ours == read_at,
        stale: tried.as_deref() != Some(upgrade::INGEST_VERSION)
            && upgrade::state(catalog).await? == upgrade::State::Stale,
    })
}

/// Fills or refreshes the catalog where that is due, and answers at once
/// where it is not or where another process is at it.
///
/// Interrupting it is harmless: rows are written over with the same content,
/// verdicts are taken as a whole at the end, and the next try is noted before
/// the first byte is asked for.
///
/// # Errors
/// When the feed cannot be read or the database fails. The next call that is
/// due tries again, after a pause that grows with every failure.
pub async fn keep(catalog: &Catalog, source: &Source) -> Result<Kept> {
    if stand(catalog).await?.due().is_none() {
        return Ok(Kept::Fresh);
    }
    let Some(held) = lock::take(catalog, false).await? else {
        return Ok(Kept::Elsewhere);
    };
    let done = locked(catalog, source).await;
    // The connection is gone either way, and the lock with it.
    if let Err(error) = held.release().await {
        tracing::debug!("{error:#}");
    }
    done
}

async fn locked(catalog: &Catalog, source: &Source) -> Result<Kept> {
    // Again, under the lock: whoever held it may have done the work.
    let stand = stand(catalog).await?;
    let Some(task) = stand.due() else {
        return Ok(Kept::Fresh);
    };
    let failures = stand.failures.saturating_add(1);
    note_try(catalog, failures, pause(failures)).await?;
    match run(catalog, source, task).await {
        Ok(kept) => {
            settle(catalog).await?;
            Ok(kept)
        }
        Err(error) => {
            let said: String = format!("{error:#}").chars().take(MOST_TROUBLE).collect();
            catalog.put_meta(TROUBLE_KEY, &said).await?;
            Err(error)
        }
    }
}

async fn run(catalog: &Catalog, source: &Source, task: Task) -> Result<Kept> {
    if task == Task::Refresh {
        return Ok(Kept::Refreshed(
            ingest::refresh_at(catalog, source, false).await?,
        ));
    }
    let feed = if speaks_more_than_english(catalog).await? {
        Feed::AllLanguages
    } else {
        Feed::English
    };
    let stored = ingest::bulk_at(catalog, source, feed, false).await?;
    anyhow::ensure!(stored > 0, "the bulk feed held no card");
    // Where the feed does not bring every fact this build reads, reading it
    // again tomorrow would not either.
    catalog
        .put_meta(UPGRADE_KEY, upgrade::INGEST_VERSION)
        .await?;
    Ok(Kept::Imported(stored))
}

/// After an attempt that ended: a feed that was taken clears the notes; one
/// whose verdicts were refused is looked at again tomorrow.
async fn settle(catalog: &Catalog) -> Result<()> {
    if catalog.verdicts_state().await?.refused.is_some() {
        return note_try(catalog, 0, DAY).await;
    }
    catalog
        .db
        .execute_unprepared(
            "WITH gone AS (DELETE FROM catalog_meta \
                 WHERE key IN ('keep_next_try', 'keep_failures', 'keep_trouble')) \
             INSERT INTO catalog_meta (key, value) \
             SELECT 'keep_read_at', value FROM catalog_meta WHERE key = 'verdicts_read_at' \
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
        )
        .await
        .context("noting the card table's reading")?;
    Ok(())
}

async fn note_try(catalog: &Catalog, failures: u32, pause: i64) -> Result<()> {
    catalog
        .db
        .execute_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "INSERT INTO catalog_meta (key, value) VALUES ($1, $2::text), \
             ($3, (extract(epoch FROM now())::bigint + $4)::text) \
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
            [
                FAILURES_KEY.into(),
                failures.to_string().into(),
                NEXT_KEY.into(),
                pause.into(),
            ],
        ))
        .await
        .context("noting the next attempt")?;
    Ok(())
}

async fn speaks_more_than_english(catalog: &Catalog) -> Result<bool> {
    catalog
        .db
        .query_one_raw(Statement::from_string(
            DbBackend::Postgres,
            // More than a handful: the English feed itself holds the cards
            // that were never printed in English.
            "SELECT count(*) > 20000 AS more FROM \
             (SELECT 1 FROM cards WHERE lang <> 'en' LIMIT 20001) other",
        ))
        .await?
        .context("the languages returned no row")?
        .try_get("", "more")
        .context("reading the languages")
}

/// The pause after `failures` in a row, in seconds.
fn pause(failures: u32) -> i64 {
    3i64.checked_pow(failures.saturating_sub(1))
        .and_then(|times| times.checked_mul(FIRST_PAUSE))
        .map_or(LONGEST, |pause| pause.min(LONGEST))
}

/// How often a gateway calls [`keep`]: the first pause is no shorter.
pub const TICK: Duration = Duration::from_secs(60);

#[cfg(test)]
mod tests {
    use super::*;

    fn read(age: i64, ours: bool) -> Stand {
        Stand {
            cards: 30_000,
            age: Some(age),
            ours,
            ..Stand::default()
        }
    }

    #[test]
    fn an_empty_table_is_filled_and_a_fresh_one_left_alone() {
        assert_eq!(Stand::default().due(), Some(Task::Import));
        assert_eq!(read(3600, true).due(), None);
        assert_eq!(read(DAY, true).due(), Some(Task::Refresh));
        // Filled before anybody noted when: not known to be fresh.
        let unknown = Stand {
            age: None,
            ..read(0, false)
        };
        assert_eq!(unknown.due(), Some(Task::Refresh));
        // Imported by a build that read less: read whole, when its day comes.
        let older = |age| Stand {
            stale: true,
            ..read(age, true)
        };
        assert_eq!(older(3600).due(), None);
        assert_eq!(older(DAY).due(), Some(Task::Import));
    }

    #[test]
    fn a_table_somebody_elses_timer_reads_is_never_read_a_second_time() {
        // Twenty-five hours: the timer is due at this moment.
        assert_eq!(read(25 * 3600, false).due(), None);
        // The timer has stopped.
        assert_eq!(read(PATIENCE, false).due(), Some(Task::Refresh));
    }

    #[test]
    fn a_failure_is_waited_out_longer_every_time() {
        let waiting = Stand {
            waits: Some(1),
            ..Stand::default()
        };
        assert_eq!(waiting.due(), None);
        let pauses: Vec<i64> = (1..=7).map(|n| pause(n) / 60).collect();
        assert_eq!(pauses, [5, 15, 45, 135, 405, 720, 720]);
        assert_eq!(pause(u32::MAX), LONGEST);
    }
}
