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
    /// State observed before the order.
    pub was: Option<String>,
    /// State observed when it returned.
    pub became: Option<String>,
}

/// Writes the line of an order and answers its id. Those older than
/// [`KEPT_DAYS`] go with it. One about an account there is none of names none
/// ([`end`]).
///
/// # Errors
///
/// When the insert fails: the order is not to be carried out then.
pub async fn begin(db: &impl ConnectionTrait, order: &Begun<'_>) -> Result<Uuid, DbErr> {
    begin_seen(db, order, None).await
}

/// Start a line with a non-identifying state, where available.
///
/// # Errors
/// When the line cannot be inserted.
pub async fn begin_seen(
    db: &impl ConnectionTrait,
    order: &Begun<'_>,
    was: Option<String>,
) -> Result<Uuid, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH old AS (DELETE FROM audit WHERE at < now() - make_interval(days => $6)) \
         INSERT INTO audit (admin, door, action, object, value, was) \
         VALUES ($1, $2, $3::text, \
             CASE WHEN $3::text LIKE 'account.%' THEN \
                 (SELECT a.id::text FROM account a WHERE a.id = $4::text::uuid) \
                 ELSE $4::text END, \
             CASE WHEN $3::text = 'table.remove' THEN \
                 (SELECT a.id::text FROM account a WHERE a.id = $5::text::uuid) \
                 ELSE $5::text END,$7) \
         RETURNING id",
        [
            order.admin.into(),
            order.door.into(),
            order.action.into(),
            order.object.into(),
            order.value.into(),
            i32::try_from(KEPT_DAYS).unwrap_or(i32::MAX).into(),
            was.into(),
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
    end_seen(db, line, done, None).await
}

/// Finish a line with the resulting state.
///
/// # Errors
/// When the update fails.
pub async fn end_seen(
    db: &impl ConnectionTrait,
    line: Uuid,
    done: Option<bool>,
    became: Option<String>,
) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "UPDATE audit SET done = $2, became=$3, \
             object = CASE WHEN action LIKE 'account.%' THEN \
                 (SELECT a.id::text FROM account a WHERE a.id = audit.object::uuid) \
                 ELSE object END, \
             value = CASE WHEN action = 'table.remove' THEN \
                 (SELECT a.id::text FROM account a WHERE a.id = audit.value::uuid) \
                 ELSE value END \
         WHERE id = $1",
        [line.into(), done.into(), became.into()],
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
    filtered(db, before, &Filter::default()).await
}

/// Bounded filters on the displayed fields.
#[derive(Default)]
pub struct Filter {
    /// Subject.
    pub player: Option<Uuid>,
    /// Exact entry.
    pub id: Option<Uuid>,
    /// Display name, tag or console name.
    pub who: Option<String>,
    /// Action.
    pub what: Option<String>,
    /// Inclusive start in Unix seconds.
    pub from: Option<i64>,
    /// Exclusive end in Unix seconds.
    pub until: Option<i64>,
}

/// Orders about one player, or all players.
///
/// # Errors
/// When the query fails.
pub async fn filtered(
    db: &impl ConnectionTrait,
    before: Option<Uuid>,
    filter: &Filter,
) -> Result<(Vec<Line>, bool), DbErr> {
    let name = filter.who.as_deref().map(super::players::Sought::parse);
    let mut lines = Line::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        format!("SELECT id, at, admin, door, action, object, value, done, was, became FROM audit \
         WHERE ($1::uuid IS NULL OR id < $1) AND ($3::text IS NULL OR \
         action LIKE 'account.%' AND object=$3 OR action='table.remove' AND value=$3)
         AND ($4::text IS NULL OR action=$4) AND ($5::bigint IS NULL OR at>=to_timestamp($5))
         AND ($6::bigint IS NULL OR at<to_timestamp($6)) AND ($7::uuid IS NULL OR id=$7)
         AND ($8::text IS NULL OR (door='console' AND admin !~* '^[a-f0-9-]{{32,36}}$' AND strpos(lower(admin),lower($8))>0)
         OR admin IN (SELECT l.central_id::text FROM central_account_link l JOIN account a ON a.id=l.account_id WHERE {}))
         ORDER BY id DESC LIMIT $2",super::players::of_name("$9","$10")),
        [before.into(), i64::from(A_PAGE + 1).into(),filter.player.map(|p|p.to_string()).into(),
        filter.what.clone().into(),filter.from.into(),filter.until.into(),filter.id.into(),filter.who.clone().into(),
        name.as_ref().map(|n|n.name.clone()).into(),name.and_then(|n|n.tag).into()],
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

/// Read only a count, policy word or state of an order's object.
///
/// # Errors
/// If the bounded read fails.
pub async fn observed(
    db: &sea_orm::DatabaseConnection,
    action: &str,
    object: &str,
) -> Result<Option<String>, DbErr> {
    let sql = match action {
        "account.ban" | "account.unban" | "account.delete" => {
            "SELECT CASE WHEN banned_at IS NOT NULL AND (banned_until IS NULL OR banned_until>now()) THEN 'banned' ELSE 'active' END AS state FROM account WHERE id=$1::text::uuid"
        }
        "card.block" => {
            "SELECT count(*)::text AS state FROM card_block WHERE card_index=$1::text::integer AND lifted_at IS NULL AND (until IS NULL OR until>now())"
        }
        "card.unblock" => {
            "SELECT count(*)::text AS state FROM card_block WHERE id=$1::text::uuid AND lifted_at IS NULL AND (until IS NULL OR until>now())"
        }
        "announcement.make" | "announcement.end" => {
            "SELECT count(*)::text AS state FROM announcement WHERE ended_at IS NULL AND until>now() AND ($1::text='' OR id::text=$1)"
        }
        "llm.access.policy" => {
            "SELECT concat(policy,' default=',default_for_registered) AS state FROM llm_profile_access WHERE profile_id=$1"
        }
        "llm.access.allow" | "llm.access.disallow" => {
            "SELECT count(*)::text AS state FROM llm_profile_allow WHERE profile_id=$1"
        }
        _ => return Ok(None),
    };
    let read = super::players::searching(db).await?;
    let row = read
        .query_one_raw(Statement::from_sql_and_values(
            read.get_database_backend(),
            sql,
            [object.into()],
        ))
        .await?;
    read.commit().await?;
    Ok(Some(match row {
        Some(row) => row.try_get("", "state")?,
        None => "absent".to_owned(),
    }))
}
