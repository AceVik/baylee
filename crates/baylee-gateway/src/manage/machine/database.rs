//! The database and its backup: `GET /manage/database`. Sizes, counts and names
//! of the gateway's own tables; no statement's text, no value and nobody's row.

use axum::Router;
use axum::extract::State;
use axum::response::Json;
use axum::routing::get;
use baylee_db::manage::machine as store;
use serde::Serialize;
use time::OffsetDateTime;

use super::super::minute::Minute;
use super::backup::{self, BackupNow};
use crate::Shared;
use crate::admin::{Refusal, db_failed};
use crate::blocks::iso;
use crate::metrics::PoolShown;
use crate::metrics::statements::{self, Timed};

/// How many tables are listed, the largest first.
const TABLES: u32 = 10;
/// How many kinds of statement are, those that took longest altogether first.
const STATEMENTS: usize = 40;

pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/manage/database", get(database))
        .route("/manage/database/detail", get(detail))
}

/// `GET /manage/database`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageDatabase {
    /// @description This gateway's clock when it answered.
    /// @openapi format: date-time
    at: String,
    /// @description When the database told its size, its tables and its
    /// connections: a minute ago at most, unless it does not answer in time.
    /// @openapi format: date-time
    told_at: String,
    /// @description `PostgreSQL`'s version.
    version: String,
    /// @description The database's size, in bytes.
    size: i64,
    /// @description Connections to it, this gateway's among them.
    connections: i64,
    /// @description The most the server takes, for all its databases together.
    connections_most: i32,
    /// @description Statements being carried out, as far as this gateway may see.
    active: i64,
    /// @description Connections that hold a transaction open and do nothing.
    idle_in_transaction: i64,
    /// @description How long the oldest statement has run, in seconds; `null`
    /// for none.
    oldest_secs: Option<i64>,
    /// @description This gateway's own connections.
    pool: PoolShown,
    /// @description The largest tables, at most ten.
    tables: Vec<TableSize>,
    /// @description How many tables there are.
    tables_in_all: i64,
    /// @description Since when their rows are counted, where the server was told
    /// to begin anew.
    /// @openapi format: date-time
    counted_since: Option<String>,
    /// @description What the gateway asked the database, by what a statement does
    /// and to which tables, those that took longest altogether first, at most
    /// forty.
    statements: Vec<Timed>,
    /// @description Since when they are timed: between 12 and 24 hours ago, or
    /// since this gateway started.
    /// @openapi format: date-time
    statements_since: String,
    /// @description The last backup, where the operator lets the gateway know
    /// (`BAYLEE_BACKUP_STAMP`).
    backup: Option<BackupNow>,
}

/// A table.
/// @openapi
#[derive(Serialize)]
pub(crate) struct TableSize {
    /// @description Its name.
    table: String,
    /// @description What it takes with its indexes, in bytes.
    bytes: i64,
    /// @description Its rows, as `PostgreSQL` reckons them.
    rows: i64,
    /// @description Rows that were deleted or changed and still take room.
    dead: i64,
    /// @description When it was last cleared of them.
    /// @openapi format: date-time
    cleared_at: Option<String>,
    /// @description When it was last looked at for the planner.
    /// @openapi format: date-time
    analysed_at: Option<String>,
}

/// What the database last told of itself, and when.
pub(crate) struct Told {
    at: OffsetDateTime,
    figures: store::Figures,
    tables: Vec<store::Table>,
}

/// The last of it.
pub(crate) type Held = Minute<(), Told>;

/// `GET /manage/database`: the database's own figures.
///
/// @route GET /manage/database
/// @scope public
/// @operation-id `manage_database`
/// @summary A gateway's database and its backup, for its administrator
/// @description Its size, its largest tables, its connections, how long the
/// gateway's questions took, and the last backup. The database is asked once a
/// minute at most, and for no longer than a moment: `told_at` says when it
/// answered last. A statement is named by what it does and to which tables; its
/// text is never told. A read is not logged.
/// @tag Administration
/// @security bearer
/// @insert `ManageRefusals`
async fn database(State(state): State<Shared>) -> Result<Json<ManageDatabase>, Refusal> {
    let told = state.manage.database.or_last((), async {
        let at = OffsetDateTime::now_utc();
        let told = store::database(&state.db, TABLES).await;
        let (figures, tables) = told.map_err(|e| db_failed(&e))?;
        Ok(Told {
            at,
            figures,
            tables,
        })
    });
    let told = told.await?;
    let figures = told.figures.clone();
    let (since, statements) = statements::told(STATEMENTS);
    Ok(Json(ManageDatabase {
        at: iso(OffsetDateTime::now_utc()),
        told_at: iso(told.at),
        version: figures.version,
        size: figures.size,
        connections: figures.connections,
        connections_most: figures.most,
        active: figures.active,
        idle_in_transaction: figures.idle_in_transaction,
        oldest_secs: figures.oldest,
        pool: state.metrics.pool(),
        tables: told
            .tables
            .iter()
            .cloned()
            .map(|of| TableSize {
                table: of.name,
                bytes: of.size,
                rows: of.rows,
                dead: of.dead,
                cleared_at: of.cleared_at,
                analysed_at: of.analysed_at,
            })
            .collect(),
        tables_in_all: figures.tables,
        counted_since: figures.counted_since,
        statements,
        statements_since: iso(since),
        backup: backup::last().await,
    }))
}

/// @openapi
#[derive(Serialize, Clone)]
pub(crate) struct DatabaseDetail {
    at: String,
    bytes: i64,
    tables: Vec<TableUse>,
    readings: Vec<DatabaseReading>,
    backup: Option<BackupNow>,
    backup_age_secs: Option<i64>,
}

/// @openapi
#[derive(Serialize, Clone)]
struct TableUse {
    table: String,
    bytes: i64,
    rows: i64,
    dead: i64,
    index_bytes: i64,
    indexed: i64,
    sequential: i64,
}

/// @openapi
#[derive(Serialize, Clone)]
struct DatabaseReading {
    /// @openapi enum: [migration, growth, connection, statement, lock]
    series: String,
    label: String,
    /// @description Unix seconds for migrations, bytes for growth, otherwise a count.
    amount: i64,
    oldest_secs: Option<i64>,
}

/// @route GET /manage/database/detail
/// @scope public
/// @operation-id `manage_database_detail`
/// @summary Table and index use, size history, migrations, activity, locks and backup
/// @tag Administration
/// @security bearer
/// @insert `ManageRefusals`
async fn detail(State(state): State<Shared>) -> Result<Json<DatabaseDetail>, Refusal> {
    let answer = state
        .manage
        .inspection
        .or((), async {
            let (bytes, tables, readings) =
                store::inspect(&state.db).await.map_err(|e| db_failed(&e))?;
            let backup = backup::last().await;
            let now = OffsetDateTime::now_utc();
            let backup_age_secs = backup
                .as_ref()
                .and_then(|b| {
                    OffsetDateTime::parse(&b.at, &time::format_description::well_known::Rfc3339)
                        .ok()
                })
                .map(|then| (now - then).whole_seconds().max(0));
            Ok(DatabaseDetail {
                at: iso(now),
                bytes,
                backup,
                backup_age_secs,
                tables: tables
                    .into_iter()
                    .map(|t| TableUse {
                        table: t.name,
                        bytes: t.size,
                        rows: t.rows,
                        dead: t.dead,
                        index_bytes: t.index_bytes,
                        indexed: t.indexed,
                        sequential: t.sequential,
                    })
                    .collect(),
                readings: readings
                    .into_iter()
                    .map(|r| DatabaseReading {
                        series: r.series,
                        label: r.label,
                        amount: r.amount,
                        oldest_secs: r.oldest,
                    })
                    .collect(),
            })
        })
        .await?;
    Ok(Json((*answer).clone()))
}
