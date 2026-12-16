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

/// Commit a world result and the party's terminal evidence in one statement.
/// A lost acknowledgement can retry the same write. Never replace a
/// recorded verdict or publish a partial set of seats.
///
/// # Errors
/// Storage failure or a turn outside the recorded range.
pub async fn finish(
    db: &impl ConnectionTrait,
    game_id: &str,
    winners: &[u8],
    turn: u32,
    reason: &str,
    party: PartyEnding,
) -> Result<(), DbErr> {
    let winners: Vec<i16> = winners.iter().copied().map(i16::from).collect();
    let turn = i32::try_from(turn).map_err(|_| DbErr::Custom("turn out of range".into()))?;
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "UPDATE game_record r SET winners=$2, turn=$3, end_reason=$4,
                                 world_life=$5, world_eliminated=$6
         FROM world_encounter e
         WHERE r.game_id=$1 AND e.game=$1::text::uuid AND r.complete
           AND r.winners IS NULL AND $3>0
           AND cardinality($5::integer[])=e.party AND cardinality($6::boolean[])=e.party",
        [
            game_id.into(),
            winners.into(),
            turn.into(),
            reason.into(),
            party.final_life.into(),
            party.eliminated.into(),
        ],
    ))
    .await?;
    Ok(())
}

/// Human-seat evidence in launch order. Earlier records leave both lists empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartyEnding {
    /// Remaining life, zeroed by the engine for eliminated seats.
    pub final_life: Vec<i32>,
    /// Whether each seat lost, independently of remaining life and the team result.
    pub eliminated: Vec<bool>,
}

/// Evidence for a completed encounter, in the original seat order.
#[derive(Debug, PartialEq, Eq)]
pub struct Verdict {
    /// Number of humans followed by the same number of house seats.
    pub party: i16,
    /// All winning seats, including eliminated teammates.
    pub winners: Vec<i16>,
    /// Evidence for the humans only, when available.
    pub ending: PartyEnding,
}

/// Party size and the authenticated verdict, once both the complete
/// recording and a positive-turn outcome have reached storage. An empty list
/// means a draw. Missing or partial evidence never means victory.
///
/// # Errors
/// Storage or decoding failure.
pub async fn finished(
    db: &impl ConnectionTrait,
    encounter: Uuid,
) -> Result<Option<Verdict>, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT e.party, r.winners, COALESCE(r.world_life, '{}'::integer[]) AS life,
                COALESCE(r.world_eliminated, '{}'::boolean[]) AS eliminated
         FROM world_encounter e
         JOIN game_record r ON r.game_id=e.game::text
         WHERE e.encounter=$1 AND r.complete AND r.turn>0 AND r.winners IS NOT NULL
           AND (r.world_life IS NULL OR cardinality(r.world_life)=e.party)",
        [encounter.into()],
    ))
    .await?
    .map(|r| {
        Ok(Verdict {
            party: r.try_get("", "party")?,
            winners: r.try_get("", "winners")?,
            ending: PartyEnding {
                final_life: r.try_get("", "life")?,
                eliminated: r.try_get("", "eliminated")?,
            },
        })
    })
    .transpose()
}
