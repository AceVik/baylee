//! The durable match, game and last authorized generation on one gateway.
use super::{ConnectionTrait, DbErr, Uuid, statement};

/// Install or confirm the placement Central supplied. The game UUID is immutable,
/// and the role may change only in a strictly newer generation.
///
/// # Errors
/// Storage failure or an out-of-range generation.
pub async fn bind(
    db: &impl ConnectionTrait,
    match_id: Uuid,
    game: Uuid,
    generation: u64,
    primary: bool,
) -> Result<bool, DbErr> {
    let generation = valid_generation(generation)?;
    Ok(db.query_one_raw(statement(db,
        "INSERT INTO ranked_run (match_id,game,generation,primary_host)
         VALUES ($1,$2,$3,$4)
         ON CONFLICT (match_id) DO UPDATE SET generation=excluded.generation,primary_host=excluded.primary_host,seen_at=clock_timestamp()
         WHERE ranked_run.game=excluded.game AND
             (ranked_run.generation < excluded.generation OR
              (ranked_run.generation=excluded.generation AND ranked_run.primary_host=excluded.primary_host))
         RETURNING game",
        vec![match_id.into(), game.into(), generation.into(), primary.into()],
    )).await?.is_some())
}

/// The table this host's engine was given when the match began here, for an
/// engine that takes the match up again. It goes with the binding.
///
/// # Errors
/// Storage failure.
pub async fn opening(
    db: &impl ConnectionTrait,
    match_id: Uuid,
    game: Uuid,
) -> Result<Option<Vec<u8>>, DbErr> {
    let row = db
        .query_one_raw(statement(
            db,
            "SELECT opening FROM ranked_run WHERE match_id=$1 AND game=$2 AND generation IS NOT NULL",
            vec![match_id.into(), game.into()],
        ))
        .await?;
    row.map_or(Ok(None), |row| row.try_get("", "opening"))
}

/// Keeps `opening` for a bound match ([`bind`]): the first one stays, and
/// `false` says that another is there or that the match is not bound.
///
/// # Errors
/// Storage failure.
pub async fn keep_opening(
    db: &impl ConnectionTrait,
    match_id: Uuid,
    game: Uuid,
    opening: &[u8],
) -> Result<bool, DbErr> {
    Ok(db
        .execute_raw(statement(
            db,
            "UPDATE ranked_run SET opening=$3 WHERE match_id=$1 AND game=$2
             AND generation IS NOT NULL AND (opening IS NULL OR opening=$3)",
            vec![match_id.into(), game.into(), opening.to_vec().into()],
        ))
        .await?
        .rows_affected()
        == 1)
}

/// A gateway can restart after Central settled the game but before deleting its
/// local binding. Remove at most 32 such rows per complete assigned-work list.
/// A full day since the last local placement also outlasts Central's 12h lease.
///
/// # Errors
/// Database failure.
pub async fn reap_absent(db: &impl ConnectionTrait, assigned: &[Uuid]) -> Result<(), DbErr> {
    if assigned.len() >= 64 {
        return Ok(());
    }
    db.execute_raw(statement(db,
        "WITH stale AS (
             SELECT match_id,generation FROM ranked_run WHERE generation IS NOT NULL
             AND seen_at < clock_timestamp()-interval '1 day' AND NOT(match_id = ANY($1::uuid[]))
             ORDER BY seen_at,match_id LIMIT 32 FOR UPDATE SKIP LOCKED)
         DELETE FROM ranked_run r USING stale s WHERE r.match_id=s.match_id AND r.generation=s.generation",
        vec![assigned.to_vec().into()],
    )).await?;
    Ok(())
}

/// Remove this exact binding once Central confirms the terminal disposition.
/// A delayed cleanup from a previous primary cannot remove its successor.
///
/// # Errors
/// Storage failure or an out-of-range generation.
pub async fn finish(
    db: &impl ConnectionTrait,
    match_id: Uuid,
    game: Uuid,
    generation: u64,
) -> Result<bool, DbErr> {
    Ok(db
        .execute_raw(statement(
            db,
            "DELETE FROM ranked_run WHERE match_id=$1 AND game=$2 AND generation=$3",
            vec![
                match_id.into(),
                game.into(),
                valid_generation(generation)?.into(),
            ],
        ))
        .await?
        .rows_affected()
        == 1)
}

fn valid_generation(generation: u64) -> Result<i64, DbErr> {
    i64::try_from(generation)
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| DbErr::Custom("invalid ranked generation".to_owned()))
}
