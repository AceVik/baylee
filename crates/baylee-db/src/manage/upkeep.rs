//! Tidying up this gateway's own tables, as an administrator orders it:
//! [`analyse`], [`vacuum`] and [`count_anew`]. Only the tables of the schema the
//! gateway works in, whoever else has one in the same database. Nothing here
//! takes a table away from its readers and writers: `VACUUM FULL` would.

use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbErr, FromQueryResult, Statement, TransactionTrait,
};

/// A table of the gateway's, quoted for a statement.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
struct Table {
    name: String,
    /// Whether this role may tidy it up. `PostgreSQL` passes over one it may
    /// not with a warning nobody would read.
    may: bool,
}

async fn tables(db: &impl ConnectionTrait) -> Result<Vec<String>, DbErr> {
    let tables = Table::find_by_statement(Statement::from_string(
        db.get_database_backend(),
        "SELECT format('%I.%I', n.nspname, c.relname) AS name, \
             has_table_privilege(c.oid, 'MAINTAIN') AS may \
         FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE n.nspname = current_schema() AND c.relkind = 'r' ORDER BY c.relname",
    ))
    .all(db)
    .await?;
    if let Some(barred) = tables.iter().find(|table| !table.may) {
        return Err(DbErr::Custom(format!(
            "this gateway may not tidy up {}",
            barred.name
        )));
    }
    Ok(tables.into_iter().map(|table| table.name).collect())
}

/// Has the database look anew at what its tables hold, so that it plans its
/// questions by it.
///
/// # Errors
///
/// When a statement fails, or the gateway may not do it to a table of its own;
/// those before it were done.
pub async fn analyse(db: &DatabaseConnection) -> Result<(), DbErr> {
    each(db, "ANALYZE").await
}

/// Gives the room of rows that are gone back to their tables, and does what
/// [`analyse`] does. Reading and writing go on meanwhile.
///
/// # Errors
///
/// As [`analyse`].
pub async fn vacuum(db: &DatabaseConnection) -> Result<(), DbErr> {
    each(db, "VACUUM (ANALYZE)").await
}

/// One statement a table, each on its own: neither runs inside a transaction,
/// and none holds the others' locks.
async fn each(db: &DatabaseConnection, what: &str) -> Result<(), DbErr> {
    for table in tables(db).await? {
        db.execute_unprepared(&format!("{what} {table}")).await?;
    }
    Ok(())
}

/// What came of [`count_anew`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anew {
    /// So many games wait to be read again.
    Waits(u64),
    /// So many finished games are in the sums and their records are not here
    /// any more: counted anew they would be missing, so nothing was forgotten.
    Gone(i64),
}

/// How many games are in the sums whose record is gone.
///
/// # Errors
///
/// When the query fails.
pub async fn gone(db: &impl ConnectionTrait) -> Result<i64, DbErr> {
    db.query_one_raw(Statement::from_string(
        db.get_database_backend(),
        "SELECT count(*) AS n FROM game_tally t WHERE NOT EXISTS \
             (SELECT FROM game_record_chunk c WHERE c.game_id = t.game_id)",
    ))
    .await?
    .map_or(Ok(0), |row| row.try_get("", "n"))
}

/// Forgets what the finished games added up to ([`super::tallies`]), so that
/// the reader in the background counts all of them anew. Only where every game
/// that was counted can be read again.
///
/// # Errors
///
/// When a statement fails; nothing was forgotten then.
pub async fn count_anew(db: &DatabaseConnection) -> Result<Anew, DbErr> {
    let work = db.begin().await?;
    // Nobody adds a game to the sums while they are emptied. In the order the
    // reader takes them, so that neither waits for the other.
    work.execute_unprepared(
        "LOCK TABLE game_record, tower_game, game_tally, deck_day, game_tally_seat, game_reported, card_day \
         IN SHARE ROW EXCLUSIVE MODE",
    )
    .await?;
    let gone = gone(&work).await?;
    if gone > 0 {
        work.rollback().await?;
        return Ok(Anew::Gone(gone));
    }
    work.execute_unprepared("DELETE FROM card_day").await?;
    work.execute_unprepared("DELETE FROM deck_day").await?;
    work.execute_unprepared("DELETE FROM range_day").await?;
    work.execute_unprepared("DELETE FROM first_play").await?;
    work.execute_unprepared("UPDATE tower_game SET summed = false WHERE summed")
        .await?;
    work.execute_unprepared("DELETE FROM game_tally").await?;
    work.execute_unprepared("DELETE FROM counted_since WHERE what = 'acts'")
        .await?;
    work.execute_unprepared("UPDATE game_reported SET tallied = false WHERE tallied")
        .await?;
    let waits = work
        .execute_unprepared("UPDATE game_record SET tallied = false, summed = false WHERE tallied")
        .await?;
    work.commit().await?;
    Ok(Anew::Waits(waits.rows_affected()))
}
