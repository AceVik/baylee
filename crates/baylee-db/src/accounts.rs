//! Deleting accounts (#292): a player's own, on request, and the guests no
//! session leads to any more ([`crate::guests::purge`]).
//!
//! One statement per deletion, and the rows an account owns go with it by
//! the cascades of 000001 and 000008: its sessions, confirmation links,
//! decks with their history, preferences and its claims on uploaded
//! pictures. The same statement takes the account's id out of what
//! administrators ordered about it ([`crate::manage::audit`]), and its owner's
//! out of the settings they made: those lines stay, and say of nobody who it was.
//!
//! The pictures themselves are files, which this crate never sees. So a
//! deletion answers which pictures the accounts claimed, and the caller
//! removes those that nobody claims any more.

use sea_orm::{ConnectionTrait, DbErr, Statement, Value};
use uuid::Uuid;

/// What a deletion took.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gone {
    /// The accounts deleted.
    pub accounts: Vec<Uuid>,
    /// Every picture one of them claimed, once each. Another account may
    /// still claim one of these.
    pub pictures: Vec<String>,
}

/// Deletes the one account `account`, answering what went. No such account
/// is an empty [`Gone`], not an error.
///
/// # Errors
///
/// When the delete fails.
pub async fn delete(db: &impl ConnectionTrait, account: Uuid) -> Result<Gone, DbErr> {
    delete_where(db, "a.id = $1", vec![account.into()]).await
}

/// Deletes every account `condition` holds for, `a` being the account, and
/// answers what went.
///
/// The pictures and the link to Baylee Central are read in the same statement
/// as the delete, from the snapshot it started with, so what its cascade
/// removes is still there to be read. An administrator who orders something is
/// named by their id at Central and stays named in the audit for as long as it
/// keeps the line.
pub(crate) async fn delete_where(
    db: &impl ConnectionTrait,
    condition: &str,
    values: Vec<Value>,
) -> Result<Gone, DbErr> {
    let sql = format!(
        "WITH gone AS (DELETE FROM account a WHERE {condition} RETURNING a.id), \
         here AS (SELECT id::text FROM gone), \
         concerned AS (UPDATE audit SET \
             object = CASE WHEN object IN (SELECT id FROM here) THEN NULL ELSE object END, \
             value = CASE WHEN value IN (SELECT id FROM here) THEN NULL ELSE value END \
             WHERE object IN (SELECT id FROM here) OR value IN (SELECT id FROM here)), \
         setter AS (UPDATE setting SET changed_by = NULL WHERE changed_by IN ( \
             SELECT l.central_id::text FROM central_account_link l JOIN gone g \
             ON l.account_id = g.id)) \
         SELECT g.id, u.image_id FROM gone g LEFT JOIN upload u ON u.account_id = g.id"
    );
    let rows = db
        .query_all_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            sql,
            values,
        ))
        .await?;
    let mut gone = Gone::default();
    for row in rows {
        gone.accounts.push(row.try_get("", "id")?);
        if let Some(picture) = row.try_get::<Option<String>>("", "image_id")? {
            gone.pictures.push(picture);
        }
    }
    gone.accounts.sort_unstable();
    gone.accounts.dedup();
    gone.pictures.sort_unstable();
    gone.pictures.dedup();
    Ok(gone)
}
