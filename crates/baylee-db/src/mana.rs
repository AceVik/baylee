//! The mana streams of recorded games (#574, `docs/protocol/records.md`
//! §"Mana payments for training", migration 37).
//!
//! The gateway checks a batch's contract, shape and bounds before it gets
//! here (`baylee_protocol::mana::Batch::check`) and writes each line back
//! from what it read; nothing here reads inside a line. A stream's head is
//! the gateway's own. The player's pseudonymous key is kept in a column of
//! its own so that the account's deletion can empty it.

use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbErr, Statement, TransactionTrait as _, Value,
};
use uuid::Uuid;

/// Whether `account` sat at `seat` of `game_id` (`game_record_seat`).
///
/// # Errors
///
/// When the statement fails.
pub async fn seated(
    db: &impl ConnectionTrait,
    game_id: &str,
    seat: u8,
    account: Uuid,
) -> Result<bool, DbErr> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            "SELECT 1 AS one FROM game_record_seat \
             WHERE game_id = $1 AND seat = $2 AND account_id = $3",
            [game_id.into(), i16::from(seat).into(), account.into()],
        ))
        .await?;
    Ok(row.is_some())
}

/// How many recorded games `account` sat at that started before `game_id`.
///
/// # Errors
///
/// When the statement fails.
pub async fn games_before(
    db: &impl ConnectionTrait,
    game_id: &str,
    account: Uuid,
) -> Result<u32, DbErr> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            "SELECT count(DISTINCT s.game_id) AS n FROM game_record_seat s \
             JOIN game_record r ON r.game_id = s.game_id \
             WHERE s.account_id = $2 \
               AND r.started_at < (SELECT started_at FROM game_record WHERE game_id = $1)",
            [game_id.into(), account.into()],
        ))
        .await?
        .ok_or_else(|| DbErr::RecordNotFound("count".into()))?;
    let n: i64 = row.try_get("", "n")?;
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

/// How many lines the stream of `seat` in `game_id` holds; `None` when it
/// has none yet.
///
/// # Errors
///
/// When the statement fails.
pub async fn kept(
    db: &impl ConnectionTrait,
    game_id: &str,
    seat: u8,
) -> Result<Option<u32>, DbErr> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            "SELECT lines FROM mana_stream WHERE game_id = $1 AND seat = $2",
            [game_id.into(), i16::from(seat).into()],
        ))
        .await?;
    row.map(|row| {
        let n: i32 = row.try_get("", "lines")?;
        Ok(u32::try_from(n).unwrap_or(0))
    })
    .transpose()
}

/// A stream's opening: what the gateway writes before its first line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// The player's pseudonymous key, 64 hex.
    pub player_key: String,
    /// The head, as JSON (`baylee_protocol::mana::Head`).
    pub head: String,
}

/// What keeping a batch came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// The stream now holds this many lines.
    Lines(u32),
    /// The batch began past the stream's end, which holds this many lines:
    /// nothing was kept, so that a stream never has a hole.
    Gap(u32),
    /// There is no stream to add to, and no opening was given.
    NoStream,
}

/// Keeps `lines` as the lines of `seat`'s stream in `game_id` from index
/// `from`, opening the stream with `opening` when it has none. A line
/// already kept at its index is not written again, so a batch sent twice
/// changes nothing.
///
/// # Errors
///
/// When a statement fails, a line included that is not JSON.
pub async fn keep(
    db: &DatabaseConnection,
    game_id: &str,
    seat: u8,
    opening: Option<&Opening>,
    from: u32,
    lines: &[String],
) -> Result<Kept, DbErr> {
    let txn = db.begin().await?;
    let backend = txn.get_database_backend();
    let seat_value = Value::from(i16::from(seat));
    if let Some(opening) = opening {
        txn.execute_raw(Statement::from_sql_and_values(
            backend,
            "INSERT INTO mana_stream (game_id, seat, player_key, head) \
             VALUES ($1, $2, $3, $4::jsonb) ON CONFLICT DO NOTHING",
            [
                game_id.into(),
                seat_value.clone(),
                opening.player_key.as_str().into(),
                opening.head.as_str().into(),
            ],
        ))
        .await?;
    }
    let Some(row) = txn
        .query_one_raw(Statement::from_sql_and_values(
            backend,
            "SELECT lines FROM mana_stream WHERE game_id = $1 AND seat = $2 FOR UPDATE",
            [game_id.into(), seat_value.clone()],
        ))
        .await?
    else {
        return Ok(Kept::NoStream);
    };
    let held: i32 = row.try_get("", "lines")?;
    let held = u32::try_from(held).unwrap_or(0);
    if from > held {
        return Ok(Kept::Gap(held));
    }
    let mut end = held;
    for (i, line) in lines.iter().enumerate() {
        let idx = from.saturating_add(u32::try_from(i).unwrap_or(u32::MAX));
        if idx < held {
            continue;
        }
        txn.execute_raw(Statement::from_sql_and_values(
            backend,
            "INSERT INTO mana_line (game_id, seat, idx, line) VALUES ($1, $2, $3, $4::jsonb)",
            [
                game_id.into(),
                seat_value.clone(),
                i64::from(idx).into(),
                line.as_str().into(),
            ],
        ))
        .await?;
        end = idx + 1;
    }
    txn.execute_raw(Statement::from_sql_and_values(
        backend,
        "UPDATE mana_stream SET lines = $3 WHERE game_id = $1 AND seat = $2",
        [game_id.into(), seat_value, i64::from(end).into()],
    ))
    .await?;
    txn.commit().await?;
    Ok(Kept::Lines(end))
}

/// Empties the player key `key` wherever a stream holds it, in its column
/// and in its head: what an account's deletion does to its streams, so
/// that no game of it is tied to another any more. How many streams.
///
/// # Errors
///
/// When the statement fails.
pub async fn forget_player(db: &impl ConnectionTrait, key: &str) -> Result<u64, DbErr> {
    let done = db
        .execute_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            "UPDATE mana_stream \
             SET player_key = NULL, head = jsonb_set(head, '{player,key}', 'null'::jsonb) \
             WHERE player_key = $1",
            [key.into()],
        ))
        .await?;
    Ok(done.rows_affected())
}

/// One seat's stream, as the export reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    /// The seat.
    pub seat: u8,
    /// The head, as JSON.
    pub head: String,
    /// The lines, as JSON, in their order.
    pub lines: Vec<String>,
}

/// Every stream of `game_id`, by seat; for the export only.
///
/// # Errors
///
/// When a statement fails.
pub async fn streams_of(db: &impl ConnectionTrait, game_id: &str) -> Result<Vec<Stream>, DbErr> {
    let backend = db.get_database_backend();
    let heads = db
        .query_all_raw(Statement::from_sql_and_values(
            backend,
            "SELECT seat, head::text AS head FROM mana_stream \
             WHERE game_id = $1 AND lines > 0 ORDER BY seat",
            [game_id.into()],
        ))
        .await?;
    let mut streams = Vec::with_capacity(heads.len());
    for row in &heads {
        let seat: i16 = row.try_get("", "seat")?;
        let seat = u8::try_from(seat).map_err(|_| DbErr::Custom("a seat out of range".into()))?;
        let head: String = row.try_get("", "head")?;
        let lines = db
            .query_all_raw(Statement::from_sql_and_values(
                backend,
                "SELECT line::text AS line FROM mana_line \
                 WHERE game_id = $1 AND seat = $2 ORDER BY idx",
                [game_id.into(), i16::from(seat).into()],
            ))
            .await?
            .iter()
            .map(|row| row.try_get::<String>("", "line"))
            .collect::<Result<Vec<_>, _>>()?;
        streams.push(Stream { seat, head, lines });
    }
    Ok(streams)
}
