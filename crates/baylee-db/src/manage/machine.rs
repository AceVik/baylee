//! The machine over months, and the database's figures about itself.
//!
//! What was measured of the machine is kept by the quarter of an hour for
//! [`KEPT_DAYS`] ([`keep`], [`kept`]): a name and a number each, so that a chart
//! has yesterday beside today and a restart of the gateway leaves no gap. The
//! figures ([`figures`], [`tables`]) are `PostgreSQL`'s own: names of tables,
//! sizes and counts, and never a statement's text, which may hold a value.

use sea_orm::{
    AccessMode, ConnectionTrait, DatabaseConnection, DbErr, FromQueryResult, Statement,
    TransactionTrait as _,
};
use time::OffsetDateTime;

use super::iso;

/// How long a quarter is kept, in days.
pub const KEPT_DAYS: i32 = 90;
/// A quarter of an hour, in seconds.
pub const QUARTER: i64 = 900;

/// Adds what was measured in the quarter that began at `at`, or puts it in the
/// place of what was there, and lets go of what is older than [`KEPT_DAYS`].
///
/// # Errors
///
/// When the write fails.
pub async fn keep(
    db: &impl ConnectionTrait,
    at: OffsetDateTime,
    measured: &[(&str, f64)],
) -> Result<(), DbErr> {
    let (names, values): (Vec<String>, Vec<f64>) = measured
        .iter()
        .filter(|(_, value)| value.is_finite())
        .map(|(what, value)| ((*what).to_owned(), *value))
        .unzip();
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH old AS (DELETE FROM machine_quarter \
             WHERE at < $1::timestamptz - make_interval(days => $4)) \
         INSERT INTO machine_quarter (what, at, value) \
         SELECT what, $1, value FROM unnest($2::text[], $3::float8[]) AS of (what, value) \
         ON CONFLICT (what, at) DO UPDATE SET value = excluded.value",
        [at.into(), names.into(), values.into(), KEPT_DAYS.into()],
    ))
    .await
    .map(drop)
}

/// A figure of a time.
#[derive(Clone, Debug, PartialEq, FromQueryResult)]
pub struct Kept {
    /// Which.
    pub what: String,
    /// When the time began, in Unix seconds.
    pub at: i64,
    /// Its mean over that time.
    pub value: f64,
}

/// What is kept from `from` until `until`, Unix seconds, each figure as the mean
/// of every `step` seconds that begin at a multiple of it, the oldest first.
///
/// # Errors
///
/// When the query fails.
pub async fn kept(
    db: &impl ConnectionTrait,
    (from, until): (i64, i64),
    step: i64,
) -> Result<Vec<Kept>, DbErr> {
    Kept::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT what, floor(extract(epoch FROM at) / $3)::bigint * $3 AS at, \
                avg(value) AS value \
         FROM machine_quarter \
         WHERE at >= to_timestamp($1) AND at < to_timestamp($2) \
         GROUP BY 1, 2 ORDER BY 2, 1",
        [from.into(), until.into(), step.max(1).into()],
    ))
    .all(db)
    .await
}

/// When the first quarter that is kept began.
///
/// # Errors
///
/// When the query fails.
pub async fn kept_since(db: &impl ConnectionTrait) -> Result<Option<OffsetDateTime>, DbErr> {
    db.query_one_raw(Statement::from_string(
        db.get_database_backend(),
        format!("SELECT min(at) AS at FROM machine_quarter WHERE what NOT LIKE '{STARTED}%'"),
    ))
    .await?
    .map_or(Ok(None), |row| row.try_get("", "at"))
}

/// What a start is called in the figures, before the version that started.
const STARTED: &str = "start ";

/// Writes that the gateway started now, in `version`. It is a figure among the
/// others and goes with those of its day.
///
/// # Errors
///
/// When the write fails.
pub async fn started(db: &impl ConnectionTrait, version: &str) -> Result<(), DbErr> {
    let what: String = STARTED.chars().chain(version.chars()).take(80).collect();
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "INSERT INTO machine_quarter (what, at, value) VALUES ($1, now(), 1) \
         ON CONFLICT (what, at) DO NOTHING",
        [what.into()],
    ))
    .await
    .map(drop)
}

/// A start of the gateway.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Start {
    /// When.
    pub at: OffsetDateTime,
    /// The version that started.
    pub version: String,
}

/// The starts since `since`, the newest first, `most` of them, and behind them
/// the last one before.
///
/// # Errors
///
/// When the query fails.
pub async fn starts(
    db: &impl ConnectionTrait,
    since: OffsetDateTime,
    most: u32,
) -> Result<Vec<Start>, DbErr> {
    Start::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH of AS (SELECT at, substr(what, length($3) + 1) AS version \
             FROM machine_quarter WHERE starts_with(what, $3)) \
         (SELECT at, version FROM of WHERE at > $1 ORDER BY at DESC LIMIT $2) \
         UNION ALL \
         (SELECT at, version FROM of WHERE at <= $1 ORDER BY at DESC LIMIT 1)",
        [since.into(), i64::from(most).into(), STARTED.into()],
    ))
    .all(db)
    .await
}

/// The mean of `what` from `from` until `until`, Unix seconds; `None` where
/// nothing of it is kept.
///
/// # Errors
///
/// When the query fails.
pub async fn mean(
    db: &impl ConnectionTrait,
    what: &str,
    (from, until): (i64, i64),
) -> Result<Option<f64>, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT avg(value) AS mean FROM machine_quarter \
         WHERE what = $1 AND at >= to_timestamp($2) AND at < to_timestamp($3)",
        [what.into(), from.into(), until.into()],
    ))
    .await?
    .map_or(Ok(None), |row| row.try_get("", "mean"))
}

/// The quarter since `since` in which `what` was highest: when it began, in
/// Unix seconds, and how high.
///
/// # Errors
///
/// When the query fails.
pub async fn highest(
    db: &impl ConnectionTrait,
    what: &str,
    since: OffsetDateTime,
) -> Result<Option<(i64, f64)>, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT extract(epoch FROM at)::bigint AS at, value FROM machine_quarter \
         WHERE what = $1 AND at >= $2 ORDER BY value DESC, at LIMIT 1",
        [what.into(), since.into()],
    ))
    .await?
    .map(|row| Ok((row.try_get("", "at")?, row.try_get("", "value")?)))
    .transpose()
}

/// The database about itself.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Figures {
    /// Its version, `18.1`.
    pub version: String,
    /// Its size, in bytes.
    pub size: i64,
    /// Connections to it, this gateway's among them.
    pub connections: i64,
    /// The most the server takes, for every database it has.
    pub most: i32,
    /// Of them carrying out a statement, as far as this role may see.
    pub active: i64,
    /// Of them holding a transaction open while they do nothing.
    pub idle_in_transaction: i64,
    /// How long the oldest statement has run, in seconds; `None` for none.
    pub oldest: Option<i64>,
    /// How many tables the gateway has.
    pub tables: i64,
    /// Since when the counts of [`Table`] are kept, RFC 3339.
    pub counted_since: Option<String>,
}

/// The figures as they are now.
///
/// # Errors
///
/// When the query fails.
pub async fn figures(db: &impl ConnectionTrait) -> Result<Figures, DbErr> {
    let sql = concat!(
        "SELECT split_part(current_setting('server_version'), ' ', 1) AS version, \
                pg_database_size(current_database()) AS size, \
                current_setting('max_connections')::int AS most, \
                a.connections, a.active, a.idle_in_transaction, a.oldest, \
                (SELECT count(*) FROM pg_class c WHERE c.relkind IN ('r', 'p') \
                    AND c.relnamespace = current_schema()::regnamespace) AS tables, \
                (SELECT ",
        iso!("s.stats_reset"),
        " FROM pg_stat_database s WHERE s.datname = current_database()) AS counted_since \
         FROM (SELECT count(*) AS connections, \
                count(*) FILTER (WHERE state = 'active' AND pid <> pg_backend_pid()) AS active, \
                count(*) FILTER (WHERE state LIKE 'idle in transaction%') AS idle_in_transaction, \
                greatest(0, extract(epoch FROM now() - min(query_start) \
                    FILTER (WHERE state = 'active' AND pid <> pg_backend_pid())))::bigint AS oldest \
             FROM pg_stat_activity WHERE datname = current_database()) a"
    );
    Figures::find_by_statement(Statement::from_string(db.get_database_backend(), sql))
        .one(db)
        .await?
        .ok_or_else(|| DbErr::RecordNotFound("the database's figures".into()))
}

/// A table of the gateway's.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Table {
    /// Its name.
    pub name: String,
    /// What it takes with its indexes and what lies beside it, in bytes.
    pub size: i64,
    /// Its rows, as `PostgreSQL` reckons them.
    pub rows: i64,
    /// Rows that were deleted or changed and still take room.
    pub dead: i64,
    /// Scans using an index since the statistics reset.
    pub indexed: i64,
    /// Sequential scans.
    pub sequential: i64,
    /// Space taken by indexes.
    pub index_bytes: i64,
    /// When it was last cleared of them, RFC 3339.
    pub cleared_at: Option<String>,
    /// When its rows were last looked at for the planner, RFC 3339.
    pub analysed_at: Option<String>,
}

/// The `most` largest tables, the largest first.
///
/// # Errors
///
/// When the query fails.
pub async fn tables(db: &impl ConnectionTrait, most: u32) -> Result<Vec<Table>, DbErr> {
    let sql = concat!(
        "SELECT s.relname AS name, pg_total_relation_size(s.relid) AS size, \
                s.n_live_tup AS rows, s.n_dead_tup AS dead, coalesce(s.idx_scan,0) AS indexed, \
                s.seq_scan AS sequential,pg_indexes_size(s.relid) AS index_bytes, ",
        iso!("greatest(s.last_vacuum, s.last_autovacuum)"),
        " AS cleared_at, ",
        iso!("greatest(s.last_analyze, s.last_autoanalyze)"),
        " AS analysed_at \
         FROM pg_stat_user_tables s WHERE s.schemaname = current_schema() \
         ORDER BY 2 DESC, 1 LIMIT $1"
    );
    Table::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        sql,
        [i64::from(most).into()],
    ))
    .all(db)
    .await
}

/// The figures and the `most` largest tables, read together. Their sizes are
/// counted on the disk, and a table somebody holds for themselves keeps whoever
/// asks for its size waiting: the store gives both up after a moment.
///
/// # Errors
///
/// When a query fails or is given up.
pub async fn database(db: &DatabaseConnection, most: u32) -> Result<(Figures, Vec<Table>), DbErr> {
    let read = db
        .begin_with_config(None, Some(AccessMode::ReadOnly))
        .await?;
    read.execute_unprepared("SET LOCAL statement_timeout = '2s'; SET LOCAL lock_timeout = '1s'")
        .await?;
    let told = (figures(&read).await?, tables(&read, most).await?);
    read.commit().await?;
    Ok(told)
}

/// The names of the gateway's tables: the only words of a statement that leave
/// it (`baylee-gateway`'s `metrics/statements.rs`).
///
/// # Errors
///
/// When the query fails.
pub async fn table_names(db: &impl ConnectionTrait) -> Result<Vec<String>, DbErr> {
    db.query_all_raw(Statement::from_string(
        db.get_database_backend(),
        "SELECT relname::text AS name FROM pg_class WHERE relkind IN ('r', 'p') \
         AND relnamespace = current_schema()::regnamespace",
    ))
    .await?
    .iter()
    .map(|row| row.try_get("", "name"))
    .collect()
}

/// Migrations, database size by UTC day, connection states, active statement
/// kinds and lock modes. No statement text leaves the database.
#[derive(FromQueryResult)]
pub struct Reading {
    /// Which of the five series.
    pub series: String,
    /// Its label.
    pub label: String,
    /// Bytes, seconds since the epoch or count according to series.
    pub amount: i64,
    /// Oldest active statement or lock wait in seconds, where known.
    pub oldest: Option<i64>,
}

/// Inspect the current database in one read-only transaction.
///
/// # Errors
/// If the read fails or a lock takes too long.
pub async fn inspect(db: &DatabaseConnection) -> Result<(i64, Vec<Table>, Vec<Reading>), DbErr> {
    let read = super::players::searching(db).await?;
    read.execute_unprepared("SET LOCAL lock_timeout='1s'")
        .await?;
    let size = figures(&read).await?.size;
    let tables = tables(&read, 512).await?;
    let rows=Reading::find_by_statement(Statement::from_string(read.get_database_backend(),
        "WITH activity AS (
          SELECT state,query_start,CASE upper(substring(ltrim(query) FROM '^[a-zA-Z]+'))
            WHEN 'SELECT' THEN 'select' WHEN 'UPDATE' THEN 'update' WHEN 'DELETE' THEN 'delete'
            WHEN 'INSERT' THEN 'insert' WHEN 'WITH' THEN 'with' WHEN 'COPY' THEN 'copy'
            WHEN 'ALTER' THEN 'alter' WHEN 'VACUUM' THEN 'vacuum' ELSE 'other' END AS kind
          FROM pg_stat_activity WHERE datname=current_database() AND pid<>pg_backend_pid())
        (SELECT 'migration' AS series,version AS label,applied_at AS amount,NULL::bigint AS oldest
         FROM seaql_migrations ORDER BY applied_at DESC,version DESC LIMIT 512)
        UNION ALL (SELECT 'growth',to_char(at AT TIME ZONE 'UTC','YYYY-MM-DD'),avg(value)::bigint,NULL::bigint
         FROM machine_quarter WHERE what='db_size' GROUP BY 2 ORDER BY 2 DESC LIMIT 90)
        UNION ALL (SELECT 'connection',coalesce(state,'unknown'),count(*),NULL::bigint FROM activity GROUP BY 2)
        UNION ALL (SELECT 'statement',kind,count(*),greatest(0,extract(epoch FROM now()-min(query_start)))::bigint
         FROM activity WHERE state='active' GROUP BY kind)
        UNION ALL (SELECT 'lock',concat(locktype,' ',mode,CASE WHEN granted THEN ' held' ELSE ' waiting' END),count(*),
           extract(epoch FROM now()-min(waitstart))::bigint FROM pg_locks
           WHERE pid IN (SELECT pid FROM pg_stat_activity WHERE datname=current_database() AND pid<>pg_backend_pid())
           GROUP BY 2 ORDER BY 2 LIMIT 256)")).all(&read).await?;
    read.commit().await?;
    Ok((size, tables, rows))
}
