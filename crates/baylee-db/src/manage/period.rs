//! The two periods a sum is asked of: the last so many days, and as many before
//! them. Everything is read as of one moment, so the sums agree, and no query
//! nor the whole may take longer than [`AT_MOST`] says.
//!
//! A sum reads the games of both periods **once**, with who sat there where it
//! asks for it ([`games`], [`chairs`]), and adds up what it
//! read: nothing is joined to a part of the games that was picked by how they
//! ended. PostgreSQL cannot tell how many games such a condition leaves (it takes
//! a `CASE` for one in two hundred), and picked plans by that guess that took
//! milliseconds for a month and minutes for a year.

use sea_orm::{
    AccessMode, ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbErr, FromQueryResult,
    IsolationLevel, QueryResult, Statement, TransactionTrait,
};
use time::{Duration, OffsetDateTime};

use super::{END, PLAYED, SAT, settled};

/// The longest period, in days.
pub const MAX_DAYS: u16 = 365;

/// What a sum's transaction is read with. No query takes longer than the first
/// line says, and the whole no longer than the second, or the store ends it. It
/// leaves the other cores to the games, and needs no shared memory,
/// of which a database in a container has little; it sorts in memory what a year
/// of games is; and compiling a query takes longer than running these.
const AT_MOST: &str = "SET LOCAL statement_timeout = '60s'; \
    SET LOCAL transaction_timeout = '90s'; \
    SET LOCAL max_parallel_workers_per_gather = 0; \
    SET LOCAL work_mem = '64MB'; \
    SET LOCAL jit = off";

/// A reading of both periods.
pub(super) struct Reading {
    read: DatabaseTransaction,
    /// The first moment of the period before, of the period, and after it.
    bounds: [OffsetDateTime; 3],
    running: Vec<String>,
}

impl Reading {
    /// Begins one over the last `days` UTC days, that of `now` among them, and
    /// as many before; `running` are the games being played.
    pub(super) async fn begin(
        db: &DatabaseConnection,
        now: OffsetDateTime,
        days: u16,
        running: &[String],
    ) -> Result<Self, DbErr> {
        let days = Duration::days(i64::from(days.clamp(1, MAX_DAYS)));
        let end = crate::stats::start_of_day(now) + Duration::DAY;
        let read = db
            .begin_with_config(
                Some(IsolationLevel::RepeatableRead),
                Some(AccessMode::ReadOnly),
            )
            .await?;
        read.execute_unprepared(AT_MOST).await?;
        Ok(Self {
            read,
            bounds: [end - days - days, end - days, end],
            running: running.to_vec(),
        })
    }

    /// The first moment of the period.
    pub(super) const fn from(&self) -> OffsetDateTime {
        self.bounds[1]
    }

    /// The rows of `sql` for the period and for the one before, each in its order:
    /// its column `now` says which one a row is of. It may name `$1`, `$2` and
    /// `$3`, the [`Self::bounds`], and `$4`, the games being played.
    pub(super) async fn halves<T: FromQueryResult>(&self, sql: &str) -> Result<[Vec<T>; 2], DbErr> {
        let [before, from, to] = self.bounds;
        let (now, before): (Vec<_>, Vec<_>) =
            Half::<T>::find_by_statement(Statement::from_sql_and_values(
                self.read.get_database_backend(),
                sql,
                [
                    before.into(),
                    from.into(),
                    to.into(),
                    self.running.clone().into(),
                ],
            ))
            .all(&self.read)
            .await?
            .into_iter()
            .partition(|half| half.now);
        Ok([now, before].map(|half| half.into_iter().map(|half| half.row).collect()))
    }

    /// The transaction, for what is of no period.
    pub(super) const fn read(&self) -> &DatabaseTransaction {
        &self.read
    }

    /// Lets go of it.
    pub(super) async fn finish(self) -> Result<(), DbErr> {
        self.read.commit().await
    }
}

/// A row and which of the two periods it is of: the column `now`.
struct Half<T> {
    now: bool,
    row: T,
}

impl<T: FromQueryResult> FromQueryResult for Half<T> {
    fn from_query_result(row: &QueryResult, prefix: &str) -> Result<Self, DbErr> {
        Ok(Self {
            now: row.try_get(prefix, "now")?,
            row: T::from_query_result(row, prefix)?,
        })
    }
}

/// What every game of a reading says, over a game `p` of [`PLAYED`]: whether it
/// is of the period (`now`) or the one before, the day it began on counted from
/// the period's first, how it `ended`, whether it has an end (`done`), whether it
/// is `over`, with an end that is all on record, and how long it took.
fn game() -> String {
    format!(
        "p.game_id, p.kind, p.format, p.turn, p.winners, p.started_at, \
         p.started_at >= $2 AS now, \
         (p.started_at AT TIME ZONE 'UTC')::date - ($2::timestamptz AT TIME ZONE 'UTC')::date \
             AS day, \
         {END} AS ended, p.ended_at IS NOT NULL AS done, {} AS over, \
         greatest(0, extract(epoch FROM p.ended_at - p.started_at))::bigint AS secs",
        settled("$4")
    )
}

/// `g`: the games begun in both periods, each once.
pub(super) fn games() -> String {
    format!(
        "g AS MATERIALIZED (SELECT {} FROM {PLAYED} p \
             WHERE p.started_at >= $1 AND p.started_at < $3)",
        game()
    )
}

/// `c`: a row for each chair of [`games`], with the game's own columns and `more`,
/// whether the chair `won`, how many `chairs` the game had and how many `people`
/// sat in them. A game nobody is known to have sat at has one row without a
/// `seat`. `join` is what `more` needs beside the game `p` and the chair `s`.
pub(super) fn chairs(more: &str, join: &str) -> String {
    format!(
        "c AS MATERIALIZED (SELECT {}, \
                s.seat, s.account_id, s.seated, s.colours, s.commander, \
                coalesce(s.seat = ANY(p.winners), false) AS won, \
                count(s.seat) OVER game AS chairs, \
                count(*) FILTER (WHERE s.seated = 'person') OVER game AS people{more} \
             FROM {PLAYED} p LEFT JOIN {SAT} s ON s.game_id = p.game_id {join} \
             WHERE p.started_at >= $1 AND p.started_at < $3 \
             WINDOW game AS (PARTITION BY p.game_id))",
        game()
    )
}
