//! The formats' ban lists as they stand, how they came to it, and who said so
//! (`docs/play/banlists-and-formats.md` §"European Highlander", §"Every
//! format's changes"; `docs/protocol/bans.md` §"The formats' lists and their changes
//! (GET /bans)").
//!
//! European Highlander's list is read from its council's page once a day
//! ([`update`]) and kept in the store; the other formats' come with the card
//! feed and are kept in the catalog. [`route`] says all of them.

pub(crate) mod route;
pub(crate) mod update;

use baylee_banlists::council::{self, Change, Group, List, Ruling};
use baylee_cards::formats::{EUROPEAN_BANS_SINCE, HIGHLANDER};
use baylee_db::format_lists::{self as store, Stored};
use sea_orm::{ConnectionTrait, DatabaseConnection};
use time::{Date, OffsetDateTime};
use uuid::Uuid;

/// The council's list in force. The one this build was compiled with stands
/// in for a store that cannot be read: it is a list, and none would admit
/// every card.
pub(crate) async fn council(db: &impl ConnectionTrait) -> List {
    match store::stored(db, HIGHLANDER).await {
        Ok(Some(stored)) => list_of(&stored.list),
        Ok(None) => List::compiled(),
        Err(e) => {
            tracing::warn!("the European Highlander list is the compiled one: {e:#}");
            List::compiled()
        }
    }
}

fn list_of(stored: &serde_json::Value) -> List {
    serde_json::from_value(stored.clone()).unwrap_or_else(|e| {
        tracing::error!("the stored European Highlander list cannot be read: {e}");
        List::compiled()
    })
}

/// The day of the list this build was compiled with.
fn compiled_since() -> Date {
    council::day(EUROPEAN_BANS_SINCE).expect("the compiled list has its day")
}

/// Puts the compiled list into a store that has none, or an older one: a
/// gateway whose readings failed or are off gets the newer list with its
/// build. Its next reading is due at `next` where none was.
pub(crate) async fn seed(
    db: &DatabaseConnection,
    today: Date,
    next: OffsetDateTime,
) -> anyhow::Result<()> {
    let compiled = List::compiled();
    let since = compiled_since();
    let changes: Vec<store::Change> = match store::stored(db, HIGHLANDER).await? {
        // What the council itself says of the past: these were banned.
        None => compiled
            .iter()
            .filter(|(_, ruling)| matches!(ruling, Ruling::Trial { .. }))
            .filter_map(|(oracle_id, ruling)| {
                let change = Change {
                    oracle_id: oracle_id.to_owned(),
                    was: Some(Ruling::Banned {
                        group: Group::Power,
                    }),
                    now: Some(ruling),
                };
                row(&change, None, since, None)
            })
            .collect(),
        Some(Stored {
            list,
            since: old,
            read_on,
            ..
        }) if read_on.unwrap_or(old) < since => compiled
            .changes_since(&list_of(&list))
            .iter()
            .filter_map(|change| row(change, None, today, None))
            .collect(),
        Some(_) => return Ok(()),
    };
    let list = serde_json::to_value(&compiled)?;
    store::put(db, HIGHLANDER, &list, since, None, next, &changes).await?;
    Ok(())
}

/// A verdict in the words of `GET /bans`.
const fn word(ruling: Option<Ruling>) -> &'static str {
    match ruling {
        None => "legal",
        Some(Ruling::Banned { .. }) => "banned",
        Some(Ruling::Trial { .. }) => "trial",
    }
}

/// A change as the store keeps it. `since` is the day the page names for the
/// whole list, where it does; a trial has its own.
fn row(
    change: &Change,
    since: Option<Date>,
    seen: Date,
    read_by: Option<&str>,
) -> Option<store::Change> {
    let (from, until) = match change.now {
        Some(Ruling::Trial { from, until }) => (Some(from), Some(until)),
        _ => (since, None),
    };
    Some(store::Change {
        oracle_id: Uuid::parse_str(&change.oracle_id).ok()?,
        was: word(change.was).to_owned(),
        now: word(change.now).to_owned(),
        since: from,
        until,
        seen,
        read_by: read_by.map(str::to_owned),
    })
}

/// `GET /admin/stats`'s ban lists.
/// @openapi
#[derive(serde::Serialize)]
pub(crate) struct ConsoleBanLists {
    /// @description The UTC day European Highlander's list was last read from
    /// its council's page and held, `null` before the first reading.
    highlander_read: Option<String>,
    /// @description Why the last reading left the old list in force, `null`
    /// where it did not.
    highlander_refused: Option<String>,
    /// @description The UTC day of the card feed the other formats' verdicts
    /// come from, `null` without one.
    feed_read: Option<String>,
    /// @description Why the last feed left the old verdicts in force, `null`
    /// where it did not.
    feed_refused: Option<String>,
}

/// How current the lists are. What cannot be read is `null` and in the log:
/// the console's other numbers do not wait for it.
pub(crate) async fn console(state: &crate::Shared) -> ConsoleBanLists {
    let stored = store::stored(&state.db, HIGHLANDER)
        .await
        .inspect_err(|e| tracing::warn!("the European Highlander list cannot be read: {e:#}"))
        .ok()
        .flatten();
    let feed = match &state.catalog {
        Some(catalog) => catalog
            .verdicts_state()
            .await
            .inspect_err(|e| tracing::warn!("the feed's state cannot be read: {e:#}"))
            .unwrap_or_default(),
        None => baylee_catalog::VerdictsState::default(),
    };
    ConsoleBanLists {
        highlander_read: stored
            .as_ref()
            .and_then(|stored| stored.read_on)
            .map(|day| day.to_string()),
        highlander_refused: stored.and_then(|stored| stored.refusal),
        feed_read: feed.read,
        feed_refused: feed.refused,
    }
}
