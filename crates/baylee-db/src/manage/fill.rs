//! While the gateway runs, build the indexes left by the administration's
//! migrations and fill in the games a ledger names, the day each account
//! was last here and the bans in force then.
//!
//! A migration runs as a gateway starts, with nobody served until it is done, and
//! what it does to a table it holds until its end. So they leave this open, and
//! [`step`] does a small part of it at a time, each on its own: a gateway may
//! stop between any two, and the next one goes on. What is not filled in is
//! `NULL` and read as unknown. `administration_fill` has a row for each part not
//! finished; a new database has none.

use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, Statement, TransactionTrait};
use uuid::Uuid;

/// The rows one step reads.
const STEP: i64 = 500;

/// The indexes, each built while games are written to its table.
const INDEXES: [(&str, &str); 4] = [
    (
        "game_record_newest",
        "CREATE INDEX CONCURRENTLY game_record_newest \
             ON game_record (started_at DESC, game_id DESC)",
    ),
    (
        "game_record_untallied",
        "CREATE INDEX CONCURRENTLY game_record_untallied \
             ON game_record (started_at) WHERE NOT tallied",
    ),
    (
        "game_record_unsummed",
        "CREATE INDEX CONCURRENTLY game_record_unsummed \
             ON game_record (tallied, game_id) WHERE NOT summed",
    ),
    (
        "tower_game_unsummed",
        "CREATE INDEX CONCURRENTLY tower_game_unsummed ON tower_game (game_id) WHERE NOT summed",
    ),
];

/// Does the next small part. `false` when nothing is left.
///
/// # Errors
///
/// When a statement fails. What the step had done is undone, and asked again it
/// does the same part.
pub async fn step(db: &DatabaseConnection) -> Result<bool, DbErr> {
    let open = db
        .query_all_raw(Statement::from_string(
            db.get_database_backend(),
            "SELECT what FROM administration_fill",
        ))
        .await?
        .iter()
        .map(|row| row.try_get("", "what"))
        .collect::<Result<Vec<String>, _>>()?;
    let open = |what: &str| open.iter().any(|open| open == what);
    // The lists of games are read by the indexes, so these come first.
    if open("indexes") {
        indexes(db).await?;
    } else if open("bans") {
        bans(db, None).await?;
        finished(db, "bans").await?;
    } else if open("games") {
        part(db, "games", GAMES).await?;
    } else if open("accounts") {
        part(db, "accounts", ACCOUNTS).await?;
    } else {
        return Ok(false);
    }
    Ok(true)
}

/// Builds the first index that is missing, or notes that none is. One whose
/// building broke off is there and of no use: it is built anew.
async fn indexes(db: &DatabaseConnection) -> Result<(), DbErr> {
    let backend = db.get_database_backend();
    for (name, create) in INDEXES {
        let whole = db
            .query_one_raw(Statement::from_sql_and_values(
                backend,
                "SELECT i.indisvalid AS whole FROM pg_index i \
                 JOIN pg_class c ON c.oid = i.indexrelid \
                 JOIN pg_namespace n ON n.oid = c.relnamespace \
                 WHERE c.relname = $1 AND n.nspname = current_schema()",
                [name.into()],
            ))
            .await?
            .map(|row| row.try_get("", "whole"))
            .transpose()?;
        if whole == Some(true) {
            continue;
        }
        if whole.is_some() {
            db.execute_unprepared(&format!("DROP INDEX CONCURRENTLY {name}"))
                .await?;
        }
        db.execute_unprepared(create).await?;
        return Ok(());
    }
    finished(db, "indexes").await
}

/// Copies the ban in force on `account`, or on every account, into its history,
/// unless it is there. Whoever changes a ban copies it first
/// ([`super::players::lifted`]), so none is lost before its turn.
pub(super) async fn bans(db: &impl ConnectionTrait, account: Option<Uuid>) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "INSERT INTO account_ban (account_id, reason, banned_at, until, banned_by) \
         SELECT id, coalesce(ban_reason, ''), banned_at, banned_until, coalesce(banned_by, '') \
         FROM account WHERE banned_at IS NOT NULL AND ($1::uuid IS NULL OR id = $1) \
         ON CONFLICT (account_id, banned_at) DO NOTHING",
        [account.into()],
    ))
    .await?;
    Ok(())
}

/// The kind of the next games, where a ledger names them. Like [`ACCOUNTS`] it
/// reads the rows after `$1` in the order of their key, `$2` at most, and answers
/// how many there were and the last one's key.
const GAMES: &str = "WITH batch AS MATERIALIZED (\
        SELECT game_id, \
            CASE WHEN pg_input_is_valid(game_id, 'uuid') THEN game_id::uuid END AS game \
        FROM game_record WHERE game_id > $1 ORDER BY game_id LIMIT $2), \
    named AS (SELECT game_id, CASE \
            WHEN EXISTS (SELECT FROM ranked_run l WHERE l.game = batch.game) THEN 'ranked' \
            WHEN EXISTS (SELECT FROM challenge_run l WHERE l.game = batch.game) THEN 'challenge' \
            WHEN EXISTS (SELECT FROM world_encounter l WHERE l.game = batch.game) \
                THEN 'adventure' END AS kind \
        FROM batch), \
    filled AS (UPDATE game_record r SET kind = named.kind FROM named \
        WHERE r.game_id = named.game_id AND named.kind IS NOT NULL AND r.kind IS NULL) \
    SELECT count(*) AS n, max(game_id) AS last FROM batch";

/// The day of an account's latest game or, without one, the day it was made.
const ACCOUNTS: &str = "WITH batch AS MATERIALIZED (\
        SELECT id FROM account \
        WHERE id > coalesce(nullif($1, ''), '00000000-0000-0000-0000-000000000000')::uuid \
        ORDER BY id LIMIT $2), \
    filled AS (UPDATE account a SET last_here = (coalesce(\
            (SELECT max(r.started_at) FROM game_record_seat s \
                JOIN game_record r ON r.game_id = s.game_id WHERE s.account_id = a.id), \
            a.created_at) AT TIME ZONE 'UTC')::date \
        FROM batch WHERE a.id = batch.id AND a.last_here IS NULL) \
    SELECT count(*) AS n, (SELECT id::text FROM batch ORDER BY id DESC LIMIT 1) AS last FROM batch";

/// Runs `batch` for the next rows of `what`, and notes how far it came or that
/// they were the last. That note is held meanwhile, so two gateways that overlap
/// do not do the same twice.
async fn part(db: &DatabaseConnection, what: &str, batch: &str) -> Result<(), DbErr> {
    let filling = db.begin().await?;
    let backend = filling.get_database_backend();
    let Some(row) = filling
        .query_one_raw(Statement::from_sql_and_values(
            backend,
            "SELECT after FROM administration_fill WHERE what = $1 FOR UPDATE",
            [what.into()],
        ))
        .await?
    else {
        return Ok(());
    };
    let after: String = row.try_get("", "after")?;
    let batch = Statement::from_sql_and_values(backend, batch, [after.into(), STEP.into()]);
    let (read, last): (i64, Option<String>) = match filling.query_one_raw(batch).await? {
        Some(row) => (row.try_get("", "n")?, row.try_get("", "last")?),
        None => (0, None),
    };
    match last.filter(|_| read == STEP) {
        Some(last) => {
            filling
                .execute_raw(Statement::from_sql_and_values(
                    backend,
                    "UPDATE administration_fill SET after = $2 WHERE what = $1",
                    [what.into(), last.into()],
                ))
                .await?;
        }
        None => finished(&filling, what).await?,
    }
    filling.commit().await
}

/// Notes that nothing is left of `what`. Who came back after a while is counted
/// from when it is known of everybody how long they were away.
async fn finished(db: &impl ConnectionTrait, what: &str) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH done AS (DELETE FROM administration_fill WHERE what = $1 RETURNING what) \
         INSERT INTO counted_since (what) SELECT 'back' FROM done WHERE what = 'accounts' \
         ON CONFLICT DO NOTHING",
        [what.into()],
    ))
    .await?;
    Ok(())
}
