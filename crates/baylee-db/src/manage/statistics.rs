//! A period in counts. No row, id or name of an account leaves this module:
//! every answer is a sum.

use sea_orm::{
    AccessMode, ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbErr, FromQueryResult,
    IsolationLevel, Statement, TransactionTrait,
};
use time::OffsetDateTime;

use super::{END, PLAYED, SAT, iso};

/// The longest period, in days.
pub const MAX_DAYS: u16 = 365;
/// The commanders listed.
const COMMANDERS: i64 = 20;
/// How many decks a commander or a colour identity must have been played with
/// to be listed: fewer would tell of a person, not of a period.
pub const LISTED_FROM: i64 = 5;
/// The name of the migration that taught the records their kind.
const KINDS: &str = "m20261225_000044_administration";

/// A period in counts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Statistics {
    /// The first day; the last is `days` later less one.
    pub first: Option<time::Date>,
    /// Since when every game says its kind.
    pub kinds_since: Option<String>,
    /// The games begun each day, by kind.
    pub kinds: Vec<Counted>,
    /// And by format.
    pub formats: Vec<Counted>,
    /// The accounts that sat in a game begun each day.
    pub players: Vec<Counted>,
    /// How long the games that ended were, all together (`kind` is `None`) and
    /// by kind.
    pub lengths: Vec<Lengths>,
    /// How many ended how.
    pub ends: Vec<Sum>,
    /// Against whom people played.
    pub against: Vec<Sum>,
    /// The commanders people played most, by `CardIndex`.
    pub commanders: Vec<CardSum>,
    /// The colours of the decks people played.
    pub colours: Vec<Sum>,
}

/// Something counted on one day.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Counted {
    /// The day, counted from the period's first, which is 0.
    pub day: i32,
    /// What was counted.
    pub what: Option<String>,
    /// How many.
    pub n: i64,
}

/// How many of something.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Sum {
    /// Of what.
    pub what: String,
    /// How many.
    pub n: i64,
}

/// How many decks had a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, FromQueryResult)]
pub struct CardSum {
    /// Its `CardIndex`.
    pub card: i32,
    /// How many.
    pub n: i64,
}

/// How long games were.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Lengths {
    /// Of which kind; all of them for `None`.
    pub kind: Option<String>,
    /// How many games.
    pub games: i64,
    /// The median, in seconds.
    pub median_secs: Option<i64>,
    /// Nine of ten took at most this long.
    pub p90_secs: Option<i64>,
    /// The median of their turns.
    pub median_turns: Option<i32>,
    /// Nine of ten had at most this many.
    pub p90_turns: Option<i32>,
}

/// The games begun in the last `days` UTC days, today among them, in counts.
/// Everything is read as of one moment, so the sums agree. A game without an
/// end is counted as cut off unless it is among `running`; those have not ended
/// and are in the daily counts alone.
///
/// # Errors
///
/// When a query fails.
pub async fn of(
    db: &DatabaseConnection,
    now: OffsetDateTime,
    days: u16,
    running: &[String],
) -> Result<Statistics, DbErr> {
    let days = days.clamp(1, MAX_DAYS);
    let first = crate::stats::start_of_day(now) - time::Duration::days(i64::from(days) - 1);
    let read = db
        .begin_with_config(
            Some(IsolationLevel::RepeatableRead),
            Some(AccessMode::ReadOnly),
        )
        .await?;
    let period = Period {
        read: &read,
        first,
        running,
    };
    let counts = Statistics {
        first: Some(first.date()),
        kinds_since: period.kinds_since().await?,
        kinds: period.daily("p.kind").await?,
        formats: period.daily("p.format").await?,
        players: period.players().await?,
        lengths: period.lengths().await?,
        ends: period.ends().await?,
        against: period.against().await?,
        commanders: period.commanders().await?,
        colours: period.colours().await?,
    };
    read.commit().await?;
    Ok(counts)
}

/// The games `p` begun since `$1`, as the end of a `FROM`.
fn period() -> String {
    format!("{PLAYED} p WHERE p.started_at >= $1")
}

/// Those of [`period`] that are over; `$2` are the ones being played.
fn over() -> String {
    format!(
        "{} AND (p.ended_at IS NOT NULL OR p.game_id <> ALL($2::text[]))",
        period()
    )
}

/// The decks people played in them, `s`.
fn decks() -> String {
    format!(
        "FROM {PLAYED} p JOIN game_record_seat s ON s.game_id = p.game_id \
         WHERE p.started_at >= $1 AND s.seated = 'person'"
    )
}

/// The day `p` began on, from the first.
const DAY: &str =
    "((p.started_at AT TIME ZONE 'UTC')::date - ($1::timestamptz AT TIME ZONE 'UTC')::date)";

/// A period being counted.
struct Period<'a> {
    read: &'a DatabaseTransaction,
    first: OffsetDateTime,
    running: &'a [String],
}

impl Period<'_> {
    /// `sql` over [`period`].
    async fn all<T: FromQueryResult>(&self, sql: String) -> Result<Vec<T>, DbErr> {
        let backend = self.read.get_database_backend();
        let statement = Statement::from_sql_and_values(backend, sql, [self.first.into()]);
        T::find_by_statement(statement).all(self.read).await
    }

    /// `sql` over [`over`].
    async fn ended(&self, sql: String) -> Result<Vec<Sum>, DbErr> {
        let values = [self.first.into(), self.running.to_vec().into()];
        let backend = self.read.get_database_backend();
        Sum::find_by_statement(Statement::from_sql_and_values(backend, sql, values))
            .all(self.read)
            .await
    }

    async fn daily(&self, what: &str) -> Result<Vec<Counted>, DbErr> {
        self.all(format!(
            "SELECT {DAY} AS day, {what} AS what, count(*) AS n FROM {} GROUP BY 1, 2 ORDER BY 1",
            period()
        ))
        .await
    }

    async fn players(&self) -> Result<Vec<Counted>, DbErr> {
        self.all(format!(
            "SELECT {DAY} AS day, NULL::text AS what, count(DISTINCT s.account_id) AS n \
             FROM {PLAYED} p JOIN {SAT} s ON s.game_id = p.game_id \
             WHERE p.started_at >= $1 AND s.account_id IS NOT NULL GROUP BY 1 ORDER BY 1"
        ))
        .await
    }

    async fn lengths(&self) -> Result<Vec<Lengths>, DbErr> {
        self.all(format!(
            "WITH g AS (SELECT p.kind, p.turn, \
                greatest(0, extract(epoch FROM p.ended_at - p.started_at))::bigint AS secs \
                FROM {} AND p.ended_at IS NOT NULL) \
             SELECT kind, count(*) AS games, \
                percentile_disc(0.5) WITHIN GROUP (ORDER BY secs) AS median_secs, \
                percentile_disc(0.9) WITHIN GROUP (ORDER BY secs) AS p90_secs, \
                percentile_disc(0.5) WITHIN GROUP (ORDER BY turn) AS median_turns, \
                percentile_disc(0.9) WITHIN GROUP (ORDER BY turn) AS p90_turns \
             FROM g GROUP BY GROUPING SETS ((), (kind)) ORDER BY kind NULLS FIRST",
            period()
        ))
        .await
    }

    async fn ends(&self) -> Result<Vec<Sum>, DbErr> {
        self.ended(format!(
            "SELECT {END} AS what, count(*) AS n FROM {} GROUP BY 1 ORDER BY 1",
            over()
        ))
        .await
    }

    async fn against(&self) -> Result<Vec<Sum>, DbErr> {
        self.ended(format!(
            "SELECT CASE \
                 WHEN people >= 2 THEN 'people' \
                 WHEN people = 1 AND models >= 1 THEN 'models' \
                 WHEN people = 1 AND houses >= 1 THEN 'house' \
                 WHEN unsaid > 0 OR chairs = 0 THEN 'unknown' \
                 ELSE 'nobody' END AS what, count(*) AS n \
             FROM (SELECT count(s.seat) AS chairs, \
                    count(*) FILTER (WHERE s.seated = 'person') AS people, \
                    count(*) FILTER (WHERE s.seated = 'model') AS models, \
                    count(*) FILTER (WHERE s.seated = 'house') AS houses, \
                    count(*) FILTER (WHERE s.seat IS NOT NULL AND s.seated IS NULL) AS unsaid \
                  FROM (SELECT p.game_id FROM {}) g \
                  LEFT JOIN {SAT} s ON s.game_id = g.game_id GROUP BY g.game_id) t \
             GROUP BY 1 ORDER BY 1",
            over()
        ))
        .await
    }

    async fn commanders(&self) -> Result<Vec<CardSum>, DbErr> {
        self.all(format!(
            "SELECT s.commander AS card, count(*) AS n {} AND s.commander IS NOT NULL \
             GROUP BY 1 HAVING count(*) >= {LISTED_FROM} ORDER BY 2 DESC, 1 LIMIT {COMMANDERS}",
            decks()
        ))
        .await
    }

    async fn colours(&self) -> Result<Vec<Sum>, DbErr> {
        self.all(format!(
            "SELECT s.colours AS what, count(*) AS n {} AND s.colours IS NOT NULL \
             GROUP BY 1 HAVING count(*) >= {LISTED_FROM} ORDER BY 2 DESC, 1",
            decks()
        ))
        .await
    }

    async fn kinds_since(&self) -> Result<Option<String>, DbErr> {
        self.read
            .query_one_raw(Statement::from_sql_and_values(
                self.read.get_database_backend(),
                format!(
                    "SELECT {} AS since FROM seaql_migrations WHERE version = $1",
                    iso!("to_timestamp(applied_at)")
                ),
                [KINDS.into()],
            ))
            .await?
            .map(|row| row.try_get("", "since"))
            .transpose()
    }
}
