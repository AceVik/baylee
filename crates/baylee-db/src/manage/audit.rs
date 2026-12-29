//! The administrators' orders at this gateway: who, what, to what and with
//! which value. A line is written before its order is carried out ([`begin`])
//! and says afterwards how that ended ([`end`]); no order goes without one.
//! What was typed, a reason or an announcement, is in none of them.

use std::collections::BTreeMap;

use sea_orm::{ConnectionTrait, DbErr, FromQueryResult, Statement};
use time::OffsetDateTime;
use uuid::Uuid;

/// How long a line is kept, in days (owner, 29.12.2026). It names the
/// administrator and, for an order about an account, that account until it is
/// deleted ([`crate::accounts`]).
pub const KEPT_DAYS: i64 = 365;
/// The most lines a page has.
pub const A_PAGE: u32 = 50;

/// An order about to be carried out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Begun<'a> {
    /// Who gives it: their account's id at Central, or a console admin's name.
    pub admin: &'a str,
    /// `client` or `console`.
    pub door: &'a str,
    /// What, `limit.set`.
    pub action: &'a str,
    /// To what: an id or a name.
    pub object: Option<&'a str>,
    /// The value it gives it.
    pub value: Option<&'a str>,
}

/// A line.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Line {
    /// Its id.
    pub id: Uuid,
    /// When the order was given.
    pub at: OffsetDateTime,
    /// Who gave it.
    pub admin: String,
    /// Through which door.
    pub door: String,
    /// What.
    pub action: String,
    /// To what; `None` too where it was an account that is deleted.
    pub object: Option<String>,
    /// The value.
    pub value: Option<String>,
    /// Whether it was carried out; `None` where nobody wrote how it ended.
    pub done: Option<bool>,
}

/// Writes the line of an order and answers its id. Those older than
/// [`KEPT_DAYS`] go with it. One about an account there is none of names none
/// ([`end`]).
///
/// # Errors
///
/// When the insert fails: the order is not to be carried out then.
pub async fn begin(db: &impl ConnectionTrait, order: &Begun<'_>) -> Result<Uuid, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH old AS (DELETE FROM audit WHERE at < now() - make_interval(days => $6)) \
         INSERT INTO audit (admin, door, action, object, value) \
         VALUES ($1, $2, $3::text, \
             CASE WHEN $3::text LIKE 'account.%' THEN \
                 (SELECT a.id::text FROM account a WHERE a.id = $4::text::uuid) \
                 ELSE $4::text END, \
             CASE WHEN $3::text = 'table.remove' THEN \
                 (SELECT a.id::text FROM account a WHERE a.id = $5::text::uuid) \
                 ELSE $5::text END) \
         RETURNING id",
        [
            order.admin.into(),
            order.door.into(),
            order.action.into(),
            order.object.into(),
            order.value.into(),
            i32::try_from(KEPT_DAYS).unwrap_or(i32::MAX).into(),
        ],
    ))
    .await?
    .ok_or_else(|| DbErr::RecordNotInserted)?
    .try_get("", "id")
}

/// Writes how the order of `line` ended; `None` where nobody knows yet. One about
/// an account there is none of keeps no id: it may be that of somebody who
/// deleted theirs while the order was carried out.
///
/// # Errors
///
/// When the update fails.
pub async fn end(db: &impl ConnectionTrait, line: Uuid, done: Option<bool>) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "UPDATE audit SET done = $2, \
             object = CASE WHEN action LIKE 'account.%' THEN \
                 (SELECT a.id::text FROM account a WHERE a.id = audit.object::uuid) \
                 ELSE object END, \
             value = CASE WHEN action = 'table.remove' THEN \
                 (SELECT a.id::text FROM account a WHERE a.id = audit.value::uuid) \
                 ELSE value END \
         WHERE id = $1",
        [line.into(), done.into()],
    ))
    .await
    .map(drop)
}

/// How many orders somebody else than `admin` gave since `since`, and when the
/// last of them was given.
///
/// # Errors
///
/// When the query fails.
pub async fn others(
    db: &impl ConnectionTrait,
    admin: &str,
    since: OffsetDateTime,
) -> Result<(i64, Option<OffsetDateTime>), DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT count(*) AS orders, max(at) AS at FROM audit WHERE at > $1 AND admin <> $2",
        [since.into(), admin.into()],
    ))
    .await?
    .map_or(Ok((0, None)), |row| {
        Ok((row.try_get("", "orders")?, row.try_get("", "at")?))
    })
}

/// A page of [`A_PAGE`] lines, the newest first, older than `before`, and
/// whether there are older ones.
///
/// # Errors
///
/// When the query fails.
pub async fn page(
    db: &impl ConnectionTrait,
    before: Option<Uuid>,
) -> Result<(Vec<Line>, bool), DbErr> {
    let mut lines = Line::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT id, at, admin, door, action, object, value, done FROM audit \
         WHERE $1::uuid IS NULL OR id < $1 ORDER BY id DESC LIMIT $2",
        [before.into(), i64::from(A_PAGE + 1).into()],
    ))
    .all(db)
    .await?;
    let more = lines.len() > A_PAGE as usize;
    lines.truncate(A_PAGE as usize);
    Ok((lines, more))
}

/// What the ids in some lines are called here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Named {
    /// An account's display name and tag, by its id.
    pub accounts: BTreeMap<String, (String, i32)>,
    /// The card a block is about, its index and its name then, by the block's
    /// id.
    pub blocks: BTreeMap<String, (i32, String)>,
}

/// What those of `ids` are called that are an account or a card's block here.
///
/// # Errors
///
/// When a query fails.
pub async fn named(db: &impl ConnectionTrait, ids: Vec<Uuid>) -> Result<Named, DbErr> {
    let mut named = Named::default();
    if ids.is_empty() {
        return Ok(named);
    }
    let rows = db.query_all_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT id::text AS id, display_name AS name, tag, NULL::int AS card \
         FROM account WHERE id = ANY($1) \
         UNION ALL \
         SELECT id::text, card_name, NULL::int, card_index FROM card_block WHERE id = ANY($1)",
        [ids.into()],
    ));
    for row in rows.await? {
        let (id, name) = (row.try_get("", "id")?, row.try_get("", "name")?);
        match (row.try_get("", "tag")?, row.try_get("", "card")?) {
            (Some(tag), _) => drop(named.accounts.insert(id, (name, tag))),
            (None, Some(card)) => drop(named.blocks.insert(id, (card, name))),
            (None, None) => {}
        }
    }
    Ok(named)
}
