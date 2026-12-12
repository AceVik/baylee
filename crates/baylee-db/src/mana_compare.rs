//! The Mana-AI's comparison batches of recorded games (`mana_compare_v1`,
//! migration 38).
//!
//! The gateway checks a batch's contract, shape and bounds before it gets
//! here (`baylee_protocol::mana_compare::Batch::check`); the seat and the
//! pseudonymous player key come from the gateway, not the batch. Stored
//! volume is bounded per seat of a game: at most `max_batches` batches and
//! `max_samples` samples.

use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, Statement, TransactionTrait as _};

/// What the gateway writes beside a batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The seat of the sender.
    pub seat: u8,
    /// The player's pseudonymous key, 64 hex.
    pub player_key: String,
    /// The terms of use in force, where there are any.
    pub terms: Option<String>,
    /// The client, as JSON.
    pub client: String,
    /// The model's name.
    pub model: String,
    /// The player's switch, `net` or `heuristic`.
    pub mode: String,
    /// The game's format.
    pub format: Option<u8>,
    /// The game's seats.
    pub seats: u8,
    /// The counts, as JSON.
    pub counts: String,
    /// The samples, a JSON array of base64 strings.
    pub samples: String,
    /// How many samples that array holds.
    pub n_samples: u32,
}

/// What keeping a batch came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// Kept.
    Kept,
    /// The seat's share of this game is full; nothing was kept.
    Full,
}

/// Keeps `row` as a batch of `game_id`, unless the seat already holds
/// `max_batches` batches or would pass `max_samples` samples.
///
/// # Errors
///
/// When a statement fails.
pub async fn keep(
    db: &DatabaseConnection,
    game_id: &str,
    row: &Row,
    max_batches: u32,
    max_samples: u32,
) -> Result<Kept, DbErr> {
    let txn = db.begin().await?;
    let backend = txn.get_database_backend();
    let seat = i16::from(row.seat);
    // One writer a seat at a time, so that the cap holds.
    txn.execute_raw(Statement::from_sql_and_values(
        backend,
        "SELECT pg_advisory_xact_lock(hashtextextended($1, 0))",
        [format!("mana_compare:{game_id}:{seat}").into()],
    ))
    .await?;
    let held = txn
        .query_one_raw(Statement::from_sql_and_values(
            backend,
            "SELECT count(*) AS batches, coalesce(sum(n_samples), 0) AS samples \
             FROM mana_compare WHERE game_id = $1 AND seat = $2",
            [game_id.into(), seat.into()],
        ))
        .await?
        .ok_or_else(|| DbErr::RecordNotFound("count".into()))?;
    let batches: i64 = held.try_get("", "batches")?;
    let samples: i64 = held.try_get("", "samples")?;
    if batches >= i64::from(max_batches)
        || samples + i64::from(row.n_samples) > i64::from(max_samples)
    {
        return Ok(Kept::Full);
    }
    txn.execute_raw(Statement::from_sql_and_values(
        backend,
        "INSERT INTO mana_compare \
         (game_id, seat, player_key, terms, client, model, mode, format, seats, \
          counts, n_samples, samples) \
         VALUES ($1, $2, $3, $4, $5::jsonb, $6, $7, $8, $9, $10::jsonb, $11, $12::jsonb)",
        [
            game_id.into(),
            seat.into(),
            row.player_key.as_str().into(),
            row.terms.clone().into(),
            row.client.as_str().into(),
            row.model.as_str().into(),
            row.mode.as_str().into(),
            row.format.map(i16::from).into(),
            i16::from(row.seats).into(),
            row.counts.as_str().into(),
            i32::try_from(row.n_samples).unwrap_or(i32::MAX).into(),
            row.samples.as_str().into(),
        ],
    ))
    .await?;
    txn.commit().await?;
    Ok(Kept::Kept)
}

/// Empties the player key `key` wherever a batch holds it: what an
/// account's deletion does, so that no game of it is tied to another any
/// more. How many batches.
///
/// # Errors
///
/// When the statement fails.
pub async fn forget_player(db: &impl ConnectionTrait, key: &str) -> Result<u64, DbErr> {
    let done = db
        .execute_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            "UPDATE mana_compare SET player_key = NULL WHERE player_key = $1",
            [key.into()],
        ))
        .await?;
    Ok(done.rows_affected())
}

/// A batch as the record export hands it on: no player key, no terms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    /// The seat of the sender.
    pub seat: u8,
    /// The client, as JSON.
    pub client: String,
    /// The model's name.
    pub model: String,
    /// The player's switch, `net` or `heuristic`.
    pub mode: String,
    /// The game's format.
    pub format: Option<u8>,
    /// The game's seats.
    pub seats: u8,
    /// The counts, as JSON.
    pub counts: String,
    /// The samples, a JSON array of base64 strings.
    pub samples: String,
}

/// The batches of one game, by seat and then by arrival.
///
/// # Errors
///
/// When the statement fails.
pub async fn batches_of(db: &impl ConnectionTrait, game_id: &str) -> Result<Vec<Batch>, DbErr> {
    let rows = db
        .query_all_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            "SELECT seat, client::text AS client, model, mode, format, seats, \
             counts::text AS counts, samples::text AS samples \
             FROM mana_compare WHERE game_id = $1 ORDER BY seat, id",
            [game_id.into()],
        ))
        .await?;
    let small = |value: i16| {
        u8::try_from(value).map_err(|_| DbErr::Custom("a small number out of range".into()))
    };
    rows.iter()
        .map(|row| {
            let format: Option<i16> = row.try_get("", "format")?;
            Ok(Batch {
                seat: small(row.try_get("", "seat")?)?,
                client: row.try_get("", "client")?,
                model: row.try_get("", "model")?,
                mode: row.try_get("", "mode")?,
                format: format.map(small).transpose()?,
                seats: small(row.try_get("", "seats")?)?,
                counts: row.try_get("", "counts")?,
                samples: row.try_get("", "samples")?,
            })
        })
        .collect()
}
