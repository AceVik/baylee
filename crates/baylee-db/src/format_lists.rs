//! A format's list read from its own page (migration 000043): the one in
//! force, its next reading, and every change the source made.
//!
//! The list is the reader's own JSON (`baylee_banlists::council::List`), kept
//! whole: it is read and replaced as one, and nothing asks for a part of it.

use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, Statement, TransactionTrait, Value};
use time::{Date, OffsetDateTime};
use uuid::Uuid;

/// The stored list of one format and where its reading stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Stored {
    /// The list in force.
    pub list: serde_json::Value,
    /// The day it took force, or the day of the snapshot it was seeded with.
    pub since: Date,
    /// The day the source was last read and said this.
    pub read_on: Option<Date>,
    /// When it is read next.
    pub next_read: OffsetDateTime,
    /// The hash of the page text the assistant was last asked about.
    pub asked: Option<String>,
    /// The day it was asked.
    pub asked_on: Option<Date>,
    /// A list that takes force later, and the day.
    pub waiting: Option<(serde_json::Value, Date)>,
    /// Why the last reading made no list.
    pub refusal: Option<String>,
}

/// One card's change, as a source made it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The card.
    pub oracle_id: Uuid,
    /// The verdict before, in the words of `GET /bans`.
    pub was: String,
    /// The verdict after.
    pub now: String,
    /// The day the source names.
    pub since: Option<Date>,
    /// The day a trial ends.
    pub until: Option<Date>,
    /// The day it was first read here.
    pub seen: Date,
    /// Who read the page, where it was not the gateway's own reader.
    pub read_by: Option<String>,
}

fn statement(db: &impl ConnectionTrait, sql: &str, values: Vec<Value>) -> Statement {
    Statement::from_sql_and_values(db.get_database_backend(), sql, values)
}

/// What is stored of `format`.
///
/// # Errors
/// When the database fails.
pub async fn stored(db: &impl ConnectionTrait, format: &str) -> Result<Option<Stored>, DbErr> {
    let row = db
        .query_one_raw(statement(
            db,
            "SELECT list, since, read_on, next_read, asked, asked_on, waiting, waiting_from, \
                    refusal \
             FROM format_list WHERE format = $1",
            vec![format.into()],
        ))
        .await?;
    row.map(|row| {
        let waiting: Option<serde_json::Value> = row.try_get("", "waiting")?;
        let from: Option<Date> = row.try_get("", "waiting_from")?;
        Ok(Stored {
            list: row.try_get("", "list")?,
            since: row.try_get("", "since")?,
            read_on: row.try_get("", "read_on")?,
            next_read: row.try_get("", "next_read")?,
            asked: row.try_get("", "asked")?,
            asked_on: row.try_get("", "asked_on")?,
            waiting: waiting.zip(from),
            refusal: row.try_get("", "refusal")?,
        })
    })
    .transpose()
}

/// Puts `list` into force for `format` with its `changes`, both or neither:
/// a list nobody can find in the history would be a ban without a day.
/// `read_on` is the day its source said so, `None` for a build's snapshot.
///
/// # Errors
/// When the database fails.
pub async fn put(
    db: &DatabaseConnection,
    format: &str,
    list: &serde_json::Value,
    since: Date,
    read_on: Option<Date>,
    next_read: OffsetDateTime,
    changes: &[Change],
) -> Result<(), DbErr> {
    let tx = db.begin().await?;
    tx.execute_raw(statement(
        &tx,
        "INSERT INTO format_list (format, list, since, read_on, next_read) \
         VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (format) DO UPDATE SET list = EXCLUDED.list, since = EXCLUDED.since, \
             read_on = coalesce(EXCLUDED.read_on, format_list.read_on), \
             waiting = NULL, waiting_from = NULL, refusal = NULL, told = NULL",
        vec![
            format.into(),
            list.clone().into(),
            since.into(),
            read_on.into(),
            next_read.into(),
        ],
    ))
    .await?;
    for change in changes {
        tx.execute_raw(statement(
            &tx,
            "INSERT INTO format_change (format, oracle_id, was, now, since, until, seen, read_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
            vec![
                format.into(),
                change.oracle_id.into(),
                change.was.as_str().into(),
                change.now.as_str().into(),
                change.since.into(),
                change.until.into(),
                change.seen.into(),
                change.read_by.clone().into(),
            ],
        ))
        .await?;
    }
    tx.commit().await
}

/// Takes the reading due at `due`, moving the next one to `next`. `false`
/// where another process took it: a page is read once a day and not once a
/// gateway.
///
/// # Errors
/// When the database fails.
pub async fn take_reading(
    db: &impl ConnectionTrait,
    format: &str,
    due: OffsetDateTime,
    next: OffsetDateTime,
) -> Result<bool, DbErr> {
    let done = db
        .execute_raw(statement(
            db,
            "UPDATE format_list SET next_read = $3 WHERE format = $1 AND next_read = $2",
            vec![format.into(), due.into(), next.into()],
        ))
        .await?;
    Ok(done.rows_affected() == 1)
}

/// Notes that the source was read on `day` and says what is in force. `now`:
/// it says so of today, so a list that waits for its day is not coming.
///
/// # Errors
/// When the database fails.
pub async fn confirmed(
    db: &impl ConnectionTrait,
    format: &str,
    day: Date,
    now: bool,
) -> Result<(), DbErr> {
    db.execute_raw(statement(
        db,
        "UPDATE format_list SET read_on = $2, refusal = NULL, \
                waiting = CASE WHEN $3 THEN NULL ELSE waiting END, \
                waiting_from = CASE WHEN $3 THEN NULL ELSE waiting_from END \
         WHERE format = $1",
        vec![format.into(), day.into(), now.into()],
    ))
    .await?;
    Ok(())
}

/// Notes why a reading made no list. The one in force stays.
///
/// # Errors
/// When the database fails.
pub async fn refused(db: &impl ConnectionTrait, format: &str, why: &str) -> Result<(), DbErr> {
    db.execute_raw(statement(
        db,
        "UPDATE format_list SET refusal = $2 WHERE format = $1",
        vec![format.into(), why.into()],
    ))
    .await?;
    Ok(())
}

/// Notes that the assistant is asked about the page text with this hash, or
/// with `None` that it was asked on `day` and read nothing.
///
/// # Errors
/// When the database fails.
pub async fn asked(
    db: &impl ConnectionTrait,
    format: &str,
    hash: Option<&str>,
    day: Date,
) -> Result<(), DbErr> {
    db.execute_raw(statement(
        db,
        "UPDATE format_list SET asked = $2, asked_on = $3 WHERE format = $1",
        vec![format.into(), hash.into(), day.into()],
    ))
    .await?;
    Ok(())
}

/// Keeps a list that takes force on `from`.
///
/// # Errors
/// When the database fails.
pub async fn wait(
    db: &impl ConnectionTrait,
    format: &str,
    list: &serde_json::Value,
    from: Date,
) -> Result<(), DbErr> {
    db.execute_raw(statement(
        db,
        "UPDATE format_list SET waiting = $2, waiting_from = $3, refusal = NULL \
         WHERE format = $1",
        vec![format.into(), list.clone().into(), from.into()],
    ))
    .await?;
    Ok(())
}

/// Whether the administrators have yet to be told `message`: `true` once for
/// each new one. An empty message forgets the last.
///
/// # Errors
/// When the database fails.
pub async fn news(db: &impl ConnectionTrait, format: &str, message: &str) -> Result<bool, DbErr> {
    let told = Some(message).filter(|message| !message.is_empty());
    let done = db
        .execute_raw(statement(
            db,
            "UPDATE format_list SET told = $2 WHERE format = $1 AND told IS DISTINCT FROM $2",
            vec![format.into(), told.into()],
        ))
        .await?;
    Ok(done.rows_affected() == 1 && told.is_some())
}

/// Every change of `format`, the newest first.
///
/// # Errors
/// When the database fails.
pub async fn changes(db: &impl ConnectionTrait, format: &str) -> Result<Vec<Change>, DbErr> {
    db.query_all_raw(statement(
        db,
        "SELECT oracle_id, was, now, since, until, seen, read_by FROM format_change \
         WHERE format = $1 ORDER BY seen DESC, id DESC",
        vec![format.into()],
    ))
    .await?
    .iter()
    .map(|row| {
        Ok(Change {
            oracle_id: row.try_get("", "oracle_id")?,
            was: row.try_get("", "was")?,
            now: row.try_get("", "now")?,
            since: row.try_get("", "since")?,
            until: row.try_get("", "until")?,
            seen: row.try_get("", "seen")?,
            read_by: row.try_get("", "read_by")?,
        })
    })
    .collect()
}
