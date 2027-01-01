//! The gateway's accounts as an administrator's client lists them, and their
//! bans. No sign-in name is read here, and none is searched.

use std::collections::BTreeMap;

use sea_orm::{
    AccessMode, ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbErr, QueryResult,
    Statement, TransactionTrait,
};
use time::OffsetDateTime;
use uuid::Uuid;

use super::iso;

/// The accounts a page holds.
pub const PAGE: u32 = 50;
/// The bans one account's page shows.
const BANS: u32 = 20;

/// Whose accounts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sought {
    /// A part of their display name; empty for all.
    pub name: String,
    /// Their tag.
    pub tag: Option<i32>,
}

impl Sought {
    /// Reads `Ada`, `#af03` and `Ada#af03`. A tag that is none finds nobody.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let text = text.trim();
        match text.rsplit_once('#') {
            None => Self {
                name: text.to_owned(),
                tag: None,
            },
            Some((name, tag)) => Self {
                name: name.trim().to_owned(),
                tag: Some(i32::from_str_radix(tag, 16).unwrap_or(-1)),
            },
        }
    }
}

/// Whether the account `a` has the name and the tag of a [`Sought`].
pub(super) fn of_name(name: &str, tag: &str) -> String {
    format!(
        "({name} = '' OR strpos(lower(a.display_name), lower({name})) > 0) \
         AND ({tag}::int4 IS NULL OR a.tag = {tag})"
    )
}

/// What a search is read in: no part of it takes longer than three seconds, for one
/// by a part of a name reads every name there is.
///
/// # Errors
/// When the store cannot start a bounded read.
pub async fn searching(db: &DatabaseConnection) -> Result<DatabaseTransaction, DbErr> {
    let read = db
        .begin_with_config(None, Some(AccessMode::ReadOnly))
        .await?;
    read.execute_unprepared("SET LOCAL statement_timeout = '3s'")
        .await?;
    Ok(read)
}

/// One account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    /// Its id.
    pub id: Uuid,
    /// What other players see.
    pub display_name: String,
    /// Its tag.
    pub tag: i32,
    /// Whether it is a guest.
    pub guest: bool,
    /// When it was made, RFC 3339 in UTC.
    pub since: String,
    /// The last UTC day it was here, where that was noted.
    pub last_here: Option<String>,
    /// The games it sat in.
    pub games: i64,
    /// Its decks.
    pub decks: i64,
    /// The ban in force.
    pub ban: Option<Ban>,
}

/// A ban.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ban {
    /// Why.
    pub reason: String,
    /// Since when.
    pub at: String,
    /// Until when; `None` for good.
    pub until: Option<String>,
    /// By whom, as the door that made it wrote them.
    pub by: String,
    /// When it was lifted.
    pub lifted_at: Option<String>,
    /// By whom.
    pub lifted_by: Option<String>,
}

/// The columns of [`Player`] over `account a`; `$1` is now.
const PLAYER: &str = concat!(
    "a.id, a.display_name, a.tag, a.guest, ",
    iso!("a.created_at"),
    " AS since, to_char(a.last_here, 'YYYY-MM-DD') AS last_here, \
     (SELECT count(*) FROM game_record_seat s WHERE s.account_id = a.id) \
       + (SELECT count(*) FROM tower_game t WHERE t.account_id = a.id) AS games, \
     (SELECT count(*) FROM deck d WHERE d.account_id = a.id) AS decks, \
     a.banned_at IS NOT NULL AND (a.banned_until IS NULL OR a.banned_until > $1) AS banned, \
     a.ban_reason, a.banned_by, ",
    iso!("a.banned_at"),
    " AS banned_at, ",
    iso!("a.banned_until"),
    " AS banned_until"
);

fn player(row: &QueryResult) -> Result<Player, DbErr> {
    let text = |column: &str| row.try_get::<Option<String>>("", column);
    Ok(Player {
        id: row.try_get("", "id")?,
        display_name: row.try_get("", "display_name")?,
        tag: row.try_get("", "tag")?,
        guest: row.try_get("", "guest")?,
        since: row.try_get("", "since")?,
        last_here: text("last_here")?,
        games: row.try_get("", "games")?,
        decks: row.try_get("", "decks")?,
        ban: if row.try_get("", "banned")? {
            Some(Ban {
                reason: text("ban_reason")?.unwrap_or_default(),
                at: text("banned_at")?.unwrap_or_default(),
                until: text("banned_until")?,
                by: text("banned_by")?.unwrap_or_default(),
                lifted_at: None,
                lifted_by: None,
            })
        } else {
            None
        },
    })
}

/// [`PAGE`] of the accounts `sought` finds after `offset`, those that were here
/// last first, and how many it finds in all.
///
/// # Errors
///
/// When a query fails.
pub async fn search(
    db: &DatabaseConnection,
    sought: &Sought,
    now: OffsetDateTime,
    offset: u32,
) -> Result<(Vec<Player>, i64), DbErr> {
    let db = searching(db).await?;
    let filter = of_name("$2", "$3");
    let values = || -> Vec<sea_orm::Value> {
        vec![now.into(), sought.name.clone().into(), sought.tag.into()]
    };
    let total = db
        .query_one_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            format!(
                "SELECT count(*) AS n FROM account a \
                 WHERE $1::timestamptz IS NOT NULL AND {filter}"
            ),
            values(),
        ))
        .await?
        .map_or(Ok(0), |row| row.try_get("", "n"))?;
    let rows = db
        .query_all_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            format!(
                "SELECT {PLAYER} FROM account a WHERE {filter} \
                 ORDER BY a.last_here DESC NULLS LAST, a.created_at DESC, a.id DESC \
                 LIMIT {PAGE} OFFSET {offset}"
            ),
            values(),
        ))
        .await?;
    db.commit().await?;
    Ok((rows.iter().map(player).collect::<Result<_, _>>()?, total))
}

/// The account `id` and its bans, the newest first; `None` for no such
/// account.
///
/// # Errors
///
/// When a query fails.
pub async fn one(
    db: &impl ConnectionTrait,
    id: Uuid,
    now: OffsetDateTime,
) -> Result<Option<(Player, Vec<Ban>)>, DbErr> {
    let backend = db.get_database_backend();
    let Some(row) = db
        .query_one_raw(Statement::from_sql_and_values(
            backend,
            format!("SELECT {PLAYER} FROM account a WHERE a.id = $2"),
            [now.into(), id.into()],
        ))
        .await?
    else {
        return Ok(None);
    };
    let bans = bans(db, id, None)
        .await?
        .into_iter()
        .map(|(_, b)| b)
        .collect();
    Ok(Some((player(&row)?, bans)))
}

/// One page of bans, including those lifted or expired.
///
/// # Errors
/// When the query fails.
pub async fn bans(
    db: &impl ConnectionTrait,
    id: Uuid,
    before: Option<Uuid>,
) -> Result<Vec<(Uuid, Ban)>, DbErr> {
    db
        .query_all_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            format!(
                "SELECT id, reason, {} AS at, {} AS until, banned_by, {} AS lifted_at, lifted_by \
                 FROM account_ban WHERE account_id = $1 \
                 AND ($2::uuid IS NULL OR (banned_at,id) < (SELECT banned_at,id FROM account_ban WHERE id=$2 AND account_id=$1)) \
                 ORDER BY banned_at DESC, id DESC LIMIT {BANS}",
                iso!("banned_at"),
                iso!("until"),
                iso!("lifted_at"),
            ),
            [id.into(),before.into()],
        ))
        .await?
        .iter()
        .map(|row| {
            Ok((row.try_get("", "id")?, Ban {
                reason: row.try_get("", "reason")?,
                at: row.try_get("", "at")?,
                until: row.try_get("", "until")?,
                by: row.try_get("", "banned_by")?,
                lifted_at: row.try_get("", "lifted_at")?,
                lifted_by: row.try_get("", "lifted_by")?,
            }))
        })
        .collect()
}

/// Those of `hands`, account ids at Baylee Central, that have an account here,
/// with its display name and tag. The console's own names are not among them.
///
/// # Errors
///
/// When the query fails.
pub async fn known(
    db: &impl ConnectionTrait,
    hands: Vec<String>,
) -> Result<BTreeMap<String, (String, i32)>, DbErr> {
    if hands.is_empty() {
        return Ok(BTreeMap::new());
    }
    db.query_all_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT l.central_id::text AS central, a.display_name, a.tag \
         FROM central_account_link l JOIN account a ON a.id = l.account_id \
         WHERE l.central_id::text = ANY($1::text[])",
        [hands.into()],
    ))
    .await?
    .iter()
    .map(|row| {
        let handle = (row.try_get("", "display_name")?, row.try_get("", "tag")?);
        Ok((row.try_get("", "central")?, handle))
    })
    .collect()
}

/// Notes a ban of `account` in its history, in the transaction that makes it and
/// before its own row says so: `at` is the moment both hold. One in force before
/// is over with it, by the same hand.
///
/// # Errors
///
/// When a statement fails.
pub async fn banned(
    db: &impl ConnectionTrait,
    account: Uuid,
    reason: &str,
    at: OffsetDateTime,
    until: Option<OffsetDateTime>,
    by: &str,
) -> Result<(), DbErr> {
    lifted(db, account, at, by).await?;
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "INSERT INTO account_ban (account_id, reason, banned_at, until, banned_by) \
         VALUES ($1, $2, $3, $4, $5)",
        [
            account.into(),
            reason.into(),
            at.into(),
            until.into(),
            by.into(),
        ],
    ))
    .await?;
    Ok(())
}

/// Notes in its history that the ban in force on `account` was lifted, in the
/// transaction that lifts it and before its own row says so.
///
/// # Errors
///
/// When the statement fails.
pub async fn lifted(
    db: &impl ConnectionTrait,
    account: Uuid,
    at: OffsetDateTime,
    by: &str,
) -> Result<(), DbErr> {
    super::fill::bans(db, Some(account)).await?;
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "UPDATE account_ban SET lifted_at = $2, lifted_by = $3 \
         WHERE account_id = $1 AND lifted_at IS NULL AND (until IS NULL OR until > $2)",
        [account.into(), at.into(), by.into()],
    ))
    .await?;
    Ok(())
}

/// Notes that `accounts` are here on the UTC day of `now`, and how many of them
/// had not been for more than 14 days, guests aside. A row that says the day
/// already is not written again.
///
/// # Errors
///
/// When the statement fails.
pub async fn are_here(
    db: &DatabaseConnection,
    accounts: Vec<Uuid>,
    now: OffsetDateTime,
) -> Result<(), DbErr> {
    if accounts.is_empty() {
        return Ok(());
    }
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH today AS (SELECT ($2::timestamptz AT TIME ZONE 'UTC')::date AS day), \
         here AS (UPDATE account SET last_here = today.day FROM today \
             WHERE account.id = ANY($1::uuid[]) AND account.last_here IS DISTINCT FROM today.day \
             RETURNING NOT account.guest AND old.last_here < today.day - 14 AS back) \
         INSERT INTO people_day (day, back) \
         SELECT today.day, count(*) FROM today, here WHERE here.back GROUP BY today.day \
         ON CONFLICT (day) DO UPDATE SET back = people_day.back + EXCLUDED.back",
        [accounts.into(), now.into()],
    ))
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Sought;

    #[test]
    fn a_search_is_a_name_a_tag_or_both() {
        let of = |name: &str, tag| Sought {
            name: name.into(),
            tag,
        };
        assert_eq!(Sought::parse(" Ada "), of("Ada", None));
        assert_eq!(Sought::parse("#af03"), of("", Some(0xaf03)));
        assert_eq!(Sought::parse("Ada#0007"), of("Ada", Some(7)));
        assert_eq!(Sought::parse("Ada#nobody"), of("Ada", Some(-1)));
        assert_eq!(Sought::parse(""), Sought::default());
    }
}
