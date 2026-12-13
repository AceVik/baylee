//! Private world encounter bindings. A realm supplies an encounter ID, never a
//! game ID. The gateway mints the latter here before handing out a single seat.
//! The durable outcome is the existing engine record, not another copy of it.

use sea_orm::{ConnectionTrait, DbErr, Statement};
use uuid::Uuid;

/// Burn the launch right. A duplicate gets no right to run another engine,
/// even if the previous one never wrote a record.
///
/// # Errors
/// Storage unavailable or an invalid party or encounter identifier.
pub async fn reserve(
    db: &impl ConnectionTrait,
    encounter: Uuid,
    party: u8,
) -> Result<Option<Uuid>, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "INSERT INTO world_encounter(encounter,party) VALUES ($1,$2)
         ON CONFLICT(encounter) DO NOTHING RETURNING game",
        [encounter.into(), i16::from(party).into()],
    ))
    .await?
    .map(|r| r.try_get("", "game"))
    .transpose()
}

/// Find the game whose lobby state must be consulted before reading a result.
///
/// # Errors
/// Storage or decoding failure.
pub async fn game(db: &impl ConnectionTrait, encounter: Uuid) -> Result<Option<Uuid>, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT game FROM world_encounter WHERE encounter=$1",
        [encounter.into()],
    ))
    .await?
    .map(|r| r.try_get("", "game"))
    .transpose()
}

/// Party size and the authenticated winner list, once both the complete
/// recording and a positive-turn outcome have reached storage. An empty list
/// means a draw. Missing or partial evidence never means victory.
///
/// # Errors
/// Storage or decoding failure.
pub async fn finished(
    db: &impl ConnectionTrait,
    encounter: Uuid,
) -> Result<Option<(i16, Vec<i16>)>, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT e.party, r.winners FROM world_encounter e
         JOIN game_record r ON r.game_id=e.game::text
         WHERE e.encounter=$1 AND r.complete AND r.turn>0 AND r.winners IS NOT NULL",
        [encounter.into()],
    ))
    .await?
    .map(|r| Ok((r.try_get("", "party")?, r.try_get("", "winners")?)))
    .transpose()
}
