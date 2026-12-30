//! What an administrator set at this gateway from the game client: a limit, a
//! switch, a maintenance, by its key. A key without a row is as the operator's
//! environment or the program has it. Who set it is their account at Central,
//! until they delete their data at this gateway ([`crate::accounts`]).

use sea_orm::{ConnectionTrait, DbErr, FromQueryResult, Statement};
use time::OffsetDateTime;

/// A row.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Setting {
    /// Which, `limit.guests`.
    pub key: String,
    /// What it is set to.
    pub value: String,
    /// Since when.
    pub changed_at: OffsetDateTime,
    /// By whom; `None` for the gateway itself and for somebody who deleted
    /// their data here.
    pub changed_by: Option<String>,
}

/// Every one that is set.
///
/// # Errors
///
/// When the query fails.
pub async fn all(db: &impl ConnectionTrait) -> Result<Vec<Setting>, DbErr> {
    Setting::find_by_statement(Statement::from_string(
        db.get_database_backend(),
        "SELECT key, value, changed_at, changed_by FROM setting ORDER BY key",
    ))
    .all(db)
    .await
}

/// Sets `key` to `value`, for `by` where it was a person's order.
///
/// # Errors
///
/// When the write fails: nothing was set then.
pub async fn set(
    db: &impl ConnectionTrait,
    key: &str,
    value: &str,
    by: Option<&str>,
) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "INSERT INTO setting (key, value, changed_by) VALUES ($1, $2, $3) \
         ON CONFLICT (key) DO UPDATE SET value = excluded.value, changed_at = now(), \
             changed_by = excluded.changed_by",
        [key.into(), value.into(), by.into()],
    ))
    .await
    .map(drop)
}

/// Forgets what `key` was set to.
///
/// # Errors
///
/// When the write fails.
pub async fn unset(db: &impl ConnectionTrait, key: &str) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "DELETE FROM setting WHERE key = $1",
        [key.into()],
    ))
    .await
    .map(drop)
}
