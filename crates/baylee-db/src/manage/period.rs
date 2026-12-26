//! The two periods a sum is asked of: the last so many days, and as many before
//! them. Everything is read as of one moment, so the sums agree, and no query
//! may take longer than [`AT_MOST`].

use sea_orm::{
    AccessMode, ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbErr, FromQueryResult,
    IsolationLevel, Statement, TransactionTrait,
};
use time::{Duration, OffsetDateTime};

use super::PLAYED;

/// The longest period, in days.
pub const MAX_DAYS: u16 = 365;

/// How long one query of a sum may take.
const AT_MOST: &str = "SET LOCAL statement_timeout = '20s'";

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

    /// The period.
    pub(super) fn now(&self) -> Period<'_> {
        self.of(1)
    }

    /// The one before it.
    pub(super) fn before(&self) -> Period<'_> {
        self.of(0)
    }

    fn of(&self, at: usize) -> Period<'_> {
        Period {
            read: &self.read,
            from: self.bounds[at],
            to: self.bounds[at + 1],
            running: &self.running,
        }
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

/// One period: from `$1` up to `$2`, which is not in it. `$3` are the games
/// being played.
#[derive(Clone, Copy)]
pub(super) struct Period<'a> {
    read: &'a DatabaseTransaction,
    from: OffsetDateTime,
    to: OffsetDateTime,
    running: &'a [String],
}

impl Period<'_> {
    /// Its first moment.
    pub(super) const fn from(&self) -> OffsetDateTime {
        self.from
    }

    /// The rows of `sql`, which may name `$1`, `$2` and `$3`.
    pub(super) async fn all<T: FromQueryResult>(&self, sql: &str) -> Result<Vec<T>, DbErr> {
        T::find_by_statement(self.statement(sql))
            .all(self.read)
            .await
    }

    /// The one row of `sql`; what there is none of is the default.
    pub(super) async fn one<T: FromQueryResult + Default>(&self, sql: &str) -> Result<T, DbErr> {
        Ok(T::find_by_statement(self.statement(sql))
            .one(self.read)
            .await?
            .unwrap_or_default())
    }

    fn statement(&self, sql: &str) -> Statement {
        Statement::from_sql_and_values(
            self.read.get_database_backend(),
            sql,
            [
                self.from.into(),
                self.to.into(),
                self.running.to_vec().into(),
            ],
        )
    }
}

/// The games `p` begun in a period, joined with `join`, as the end of a `FROM`.
pub(super) fn begun(join: &str) -> String {
    format!("{PLAYED} p {join} WHERE p.started_at >= $1 AND p.started_at < $2")
}

/// Those of [`begun`] that are over.
pub(super) fn over(join: &str) -> String {
    format!(
        "{} AND (p.ended_at IS NOT NULL OR p.game_id <> ALL($3::text[]))",
        begun(join)
    )
}
